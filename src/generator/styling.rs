use std::fs;
use std::path::Path;
use std::time::Duration;

use crate::colors::{ColorValue, Gray, Rgb};
use crate::config::{EyeColorConfig, GradientConfig, MergeConfig};
use crate::enums::{ColorModel, GradientType};
use crate::error::QrCodeError;
use crate::generator::QrCode;

impl QrCode {
    /// Switches the color model to [`ColorModel::Rgb`] and converts existing colors.
    #[must_use]
    pub fn rgb(&self) -> Self {
        let mut next = self.clone();
        next.config.color_model = ColorModel::Rgb;
        next.config.color = ColorValue::Rgb(next.config.color.to_rgb());
        next.config.background_color = ColorValue::Rgb(next.config.background_color.to_rgb());
        next
    }

    /// Switches the color model to [`ColorModel::Cmyk`] and converts existing colors.
    #[must_use]
    pub fn cmyk(&self) -> Self {
        let mut next = self.clone();
        next.config.color_model = ColorModel::Cmyk;
        next.config.color = ColorValue::Cmyk(next.config.color.to_cmyk());
        next.config.background_color = ColorValue::Cmyk(next.config.background_color.to_cmyk());
        next
    }

    /// Sets grayscale foreground (`0..=100`) and optional background (`0..=100`, defaults to `100` white).
    #[must_use]
    pub fn gray(&self, value: u8, background: Option<u8>) -> Self {
        let mut next = self.clone();
        match Gray::new(value) {
            Ok(fg) => next.config.color = ColorValue::Gray(fg),
            Err(err) => next.record_error(err),
        }
        let bg_val = background.unwrap_or(100);
        match Gray::new(bg_val) {
            Ok(bg) => next.config.background_color = ColorValue::Gray(bg),
            Err(err) => next.record_error(err),
        }
        next.config.color_model = ColorModel::Gray;
        next
    }

    /// Sets the foreground color.
    #[must_use]
    pub fn color(&self, color: impl Into<ColorValue>) -> Self {
        let mut next = self.clone();
        next.config.color = color.into();
        next
    }

    /// Sets the background color.
    #[must_use]
    pub fn background_color(&self, color: impl Into<ColorValue>) -> Self {
        let mut next = self.clone();
        next.config.background_color = color.into();
        next
    }

    /// Applies a foreground color gradient across QR modules.
    #[must_use]
    pub fn gradient(&self, start: Rgb, end: Rgb, gradient_type: GradientType) -> Self {
        let mut next = self.clone();
        next.config.gradient = Some(GradientConfig {
            start,
            end,
            gradient_type,
        });
        next
    }

    /// Sets custom outer (and optional inner) colors for eye `eye_number` (`0` = top-left,
    /// `1` = bottom-left, `2` = top-right).
    #[must_use]
    pub fn eye_color(&self, eye_number: usize, outer: Rgb, inner: Option<Rgb>) -> Self {
        let mut next = self.clone();
        if eye_number > 2 {
            next.record_error(QrCodeError::InvalidEyeNumber(eye_number));
        } else {
            next.config.eye_colors[eye_number] = Some(EyeColorConfig { outer, inner });
        }
        next
    }

    /// Merges a raster logo file at `path` into the center of the QR code (`percentage` in `0.01..=0.50`).
    #[must_use]
    pub fn merge(&self, path: impl AsRef<Path>, percentage: f32) -> Self {
        let mut next = self.clone();
        let target = path.as_ref();
        match fs::read(target) {
            Ok(bytes) => return next.merge_bytes(bytes, percentage),
            Err(err) => next.record_error(QrCodeError::MergeImageRead {
                path: target.display().to_string(),
                message: err.to_string(),
            }),
        }
        next
    }

    /// Merges raw raster logo bytes into the center of the QR code (`percentage` in `0.01..=0.50`).
    #[must_use]
    pub fn merge_bytes(&self, bytes: Vec<u8>, percentage: f32) -> Self {
        let mut next = self.clone();
        if !percentage.is_finite() || percentage < 0.01 || percentage > 0.50 {
            next.record_error(QrCodeError::InvalidMergePercentage(percentage));
        } else {
            next.config.merge = Some(MergeConfig {
                data: bytes,
                percentage,
            });
        }
        next
    }

    /// Enables in-memory caching for generated QR codes with the specified TTL.
    #[must_use]
    pub fn cache(&self, ttl: Duration) -> Self {
        let mut next = self.clone();
        next.config.cache_enabled = true;
        next.config.cache_ttl = Some(ttl);
        next
    }

    /// Disables caching for this generator instance.
    #[must_use]
    pub fn without_cache(&self) -> Self {
        let mut next = self.clone();
        next.config.cache_enabled = false;
        next
    }

    /// Sets the named Laravel cache store used by `QrCode::generate_cached` and
    /// `QrCode::generate_data_cached` (requires the `laravel` feature).
    #[must_use]
    pub fn cache_store(&self, store: impl Into<String>) -> Self {
        let mut next = self.clone();
        next.config.cache_store = Some(store.into());
        next
    }
}
