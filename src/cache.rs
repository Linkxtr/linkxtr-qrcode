//! Thread-safe in-memory TTL cache for generated QR codes.

use std::collections::HashMap;
use std::sync::{LazyLock, RwLock};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

use crate::colors::ColorValue;
use crate::config::QrCodeConfig;
use crate::enums::Format;
use crate::error::QrCodeError;
use crate::renderers;
use crate::result::QrCodeResult;

const DEFAULT_CACHE_TTL: Duration = Duration::from_secs(86_400);

#[derive(Debug, Clone)]
struct CacheEntry {
    bytes: Vec<u8>,
    format: Format,
    expires_at: Instant,
}

/// Thread-safe in-memory cache storing rendered QR code outputs with per-entry TTLs.
#[derive(Debug, Default)]
pub struct QrCodeCache {
    entries: RwLock<HashMap<String, CacheEntry>>,
}

static GLOBAL_CACHE: LazyLock<QrCodeCache> = LazyLock::new(QrCodeCache::new);

impl QrCodeCache {
    /// Creates an empty in-memory QR code cache.
    #[must_use]
    pub fn new() -> Self {
        Self {
            entries: RwLock::new(HashMap::new()),
        }
    }

    /// Returns a reference to the process-wide default QR code cache.
    #[must_use]
    pub fn global() -> &'static Self {
        &GLOBAL_CACHE
    }

    /// Computes a deterministic cache key for `(config, payload)`.
    #[must_use]
    pub fn cache_key(config: &QrCodeConfig, payload: &str) -> String {
        let mut hasher = Sha256::new();
        hash_str(&mut hasher, payload);
        hasher.update(config.size.to_le_bytes());
        hasher.update(config.margin.to_le_bytes());
        hash_str(&mut hasher, config.format.as_str());
        hash_str(&mut hasher, config.error_correction.as_str());
        hash_str(&mut hasher, config.style.as_str());
        hasher.update(config.style_size.to_bits().to_le_bytes());
        hash_str(&mut hasher, config.eye_style.as_str());
        hash_str(
            &mut hasher,
            config.internal_eye_style.map_or("none", |s| s.as_str()),
        );
        hash_color(&mut hasher, config.color);
        hash_color(&mut hasher, config.background_color);
        hash_str(&mut hasher, config.color_model.as_str());

        if let Some(grad) = config.gradient {
            hasher.update([1]);
            hash_color(&mut hasher, ColorValue::Rgb(grad.start));
            hash_color(&mut hasher, ColorValue::Rgb(grad.end));
            hash_str(&mut hasher, grad.gradient_type.as_str());
        } else {
            hasher.update([0]);
        }

        for eye in config.eye_colors {
            match eye {
                Some(ec) => {
                    hasher.update([1]);
                    hash_color(&mut hasher, ColorValue::Rgb(ec.outer));
                    match ec.inner {
                        Some(inner) => {
                            hasher.update([1]);
                            hash_color(&mut hasher, ColorValue::Rgb(inner));
                        }
                        None => hasher.update([0]),
                    }
                }
                None => hasher.update([0]),
            }
        }

        if let Some(merge) = &config.merge {
            hasher.update([1]);
            hasher.update((merge.data.len() as u64).to_le_bytes());
            hasher.update(&merge.data);
            hasher.update(merge.percentage.to_bits().to_le_bytes());
        } else {
            hasher.update([0]);
        }

        format!("qrcode_v1_{}", hex::encode(hasher.finalize()))
    }

    /// Retrieves a cached result if present and unexpired, or renders and stores it.
    ///
    /// When `config.cache_enabled` is `false`, rendering executes directly and bypasses the cache.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError`] if rendering fails.
    pub fn get_or_render(
        &self,
        config: &QrCodeConfig,
        payload: &str,
    ) -> Result<QrCodeResult, QrCodeError> {
        if !config.cache_enabled {
            return renderers::render(config, payload);
        }

        let key = Self::cache_key(config, payload);
        let now = Instant::now();

        if let Some(hit) = self.get_fresh(&key, now) {
            return Ok(hit);
        }

        let result = renderers::render(config, payload)?;
        let ttl = config.cache_ttl.unwrap_or(DEFAULT_CACHE_TTL);
        if !ttl.is_zero() {
            self.insert(key, &result, now + ttl);
        }
        Ok(result)
    }

    /// Returns a cached [`QrCodeResult`] if present and not expired at `now`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<QrCodeResult> {
        self.get_fresh(key, Instant::now())
    }

    /// Removes all entries from the cache.
    pub fn clear(&self) {
        if let Ok(mut map) = self.entries.write() {
            map.clear();
        }
    }

    /// Returns the number of currently stored entries (including any not yet pruned).
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.read().map(|map| map.len()).unwrap_or(0)
    }

    /// Returns `true` if the cache contains no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn get_fresh(&self, key: &str, now: Instant) -> Option<QrCodeResult> {
        let map = self.entries.read().ok()?;
        let entry = map.get(key)?;
        if entry.expires_at > now {
            Some(QrCodeResult::new(entry.bytes.clone(), entry.format))
        } else {
            None
        }
    }

    fn insert(&self, key: String, result: &QrCodeResult, expires_at: Instant) {
        if let Ok(mut map) = self.entries.write() {
            map.retain(|_, entry| entry.expires_at > Instant::now());
            map.insert(
                key,
                CacheEntry {
                    bytes: result.as_bytes().to_vec(),
                    format: result.format(),
                    expires_at,
                },
            );
        }
    }
}

fn hash_str(hasher: &mut Sha256, value: &str) {
    hasher.update((value.len() as u64).to_le_bytes());
    hasher.update(value.as_bytes());
}

fn hash_color(hasher: &mut Sha256, color: ColorValue) {
    match color {
        ColorValue::Rgb(c) => {
            hasher.update([0, c.r, c.g, c.b, c.a]);
        }
        ColorValue::Cmyk(c) => {
            hasher.update([1, c.c, c.m, c.y, c.k, c.a]);
        }
        ColorValue::Gray(c) => {
            hasher.update([2, c.value, c.a]);
        }
    }
}
