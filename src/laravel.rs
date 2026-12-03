//! Laravel for Rust integration: [`QrCodeServiceProvider`], HTTP [`IntoResponse`],
//! `laravel::cache` integration, MiniJinja `qrcode(...)` view helper, and `qrcode:generate`
//! Artisan command.

mod command;
mod view;

use std::time::Duration;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::{IntoResponse, Response, StatusCode, header};
use serde::{Deserialize, Serialize};

use crate::cache::QrCodeCache;
use crate::config::QrCodeConfig;
use crate::data_types::DataType;
use crate::enums::{ErrorCorrectionLevel, Format};
use crate::error::QrCodeError;
use crate::generator::QrCode;
use crate::renderers;
use crate::result::QrCodeResult;

pub use command::GenerateQrCodeCommand;
pub use view::add_template_function;

const DEFAULT_LARAVEL_CACHE_TTL: Duration = Duration::from_secs(3_600);

/// Laravel for Rust service provider registering [`QrCodeConfig`], [`QrCode`] singleton,
/// the MiniJinja `qrcode(...)` view helper, and the `qrcode:generate` console command.
#[derive(Debug, Default, Clone, Copy)]
pub struct QrCodeServiceProvider;

impl ServiceProvider for QrCodeServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let mut qr_config = QrCodeConfig::default();

        if let Some(format) = env.get::<Format>("QRCODE_FORMAT") {
            qr_config.format = format;
        }
        if let Some(size) = env.get::<u32>("QRCODE_SIZE")
            && size > 0
        {
            qr_config.size = size;
        }
        if let Some(margin) = env.get::<u32>("QRCODE_MARGIN") {
            qr_config.margin = margin;
        }
        if let Some(ec) = env.get::<ErrorCorrectionLevel>("QRCODE_ERROR_CORRECTION") {
            qr_config.error_correction = ec;
        }
        if let Some(enabled) = env.get::<bool>("QRCODE_CACHE_ENABLED") {
            qr_config.cache_enabled = enabled;
        }
        if let Some(ttl_secs) = env.get::<u64>("QRCODE_CACHE_TTL") {
            qr_config.cache_ttl = Some(Duration::from_secs(ttl_secs));
        }
        if let Some(store) = env.get::<String>("QRCODE_CACHE_STORE")
            && !store.trim().is_empty()
        {
            qr_config.cache_store = Some(store);
        }

        config.set(qr_config);
    }

    fn register(&self, app: &mut Registrar) {
        let view_qr = QrCode::from_config(app.config().section::<QrCodeConfig>().clone());

        app.singleton(|app| async move {
            let config = app.config().section::<QrCodeConfig>().clone();
            Ok(QrCode::from_config(config))
        });

        app.commands().add::<GenerateQrCodeCommand>();
        view::add_template_function(app.views(), view_qr);
    }
}

impl IntoResponse for QrCodeResult {
    fn into_response(self) -> Response {
        let mime = self.mime_type();
        let etag = self.etag();

        Response::new(self.into_bytes())
            .with_status(StatusCode::OK)
            .with_headers([
                (header::CONTENT_TYPE, mime.to_owned()),
                (header::ETAG, etag),
                (header::CACHE_CONTROL, "private, max-age=86400".to_owned()),
            ])
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct CachedQrCode {
    bytes: Vec<u8>,
    format: Format,
}

impl QrCode {
    /// Generates a QR code for `text` using Laravel's configured cache backend when
    /// `config().cache_enabled` is `true`.
    ///
    /// Uses [`QrCodeConfig::cache_store`] when set, or falls back to the default `laravel::cache`
    /// store. When caching is disabled (`cache_enabled == false`), rendering runs directly.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError`] if configuration validation, cache lookup/storage, encoding, or
    /// rendering fails.
    pub async fn generate_cached(
        &self,
        text: impl AsRef<str>,
    ) -> Result<QrCodeResult, QrCodeError> {
        self.validate_pending_error()?;
        let payload = text.as_ref();

        if !self.config().cache_enabled {
            return renderers::render(self.config(), payload);
        }

        let key = QrCodeCache::cache_key(self.config(), payload);
        let repo = resolve_cache_store(self.config().cache_store.as_deref())?;

        if let Some(cached) = repo
            .get::<CachedQrCode>(&key)
            .await
            .map_err(|err| QrCodeError::CacheFailed(err.to_string()))?
        {
            return Ok(QrCodeResult::new(cached.bytes, cached.format));
        }

        let result = renderers::render(self.config(), payload)?;
        let ttl = self.config().cache_ttl.unwrap_or(DEFAULT_LARAVEL_CACHE_TTL);
        if !ttl.is_zero() {
            let entry = CachedQrCode {
                bytes: result.as_bytes().to_vec(),
                format: result.format(),
            };
            repo.put(&key, entry, ttl)
                .await
                .map_err(|err| QrCodeError::CacheFailed(err.to_string()))?;
        }

        Ok(result)
    }

    /// Generates a QR code for a structured [`DataType`] using Laravel's cache backend when
    /// `config().cache_enabled` is `true`.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError`] if payload validation, cache lookup/storage, encoding, or rendering
    /// fails.
    pub async fn generate_data_cached(
        &self,
        data: &impl DataType,
    ) -> Result<QrCodeResult, QrCodeError> {
        let payload = data.payload()?;
        self.generate_cached(payload).await
    }
}

fn resolve_cache_store(
    store_name: Option<&str>,
) -> Result<laravel::cache::Repository, QrCodeError> {
    match store_name {
        Some(name) => laravel::cache::store(name),
        None => laravel::cache::manager().default_store(),
    }
    .map_err(|err| QrCodeError::CacheFailed(err.to_string()))
}
