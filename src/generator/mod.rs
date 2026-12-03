//! Immutable, cloneable fluent [`QrCode`] generator matching `linkxtr/laravel-qrcode`.

mod data_type_methods;
mod styling;

use std::path::Path;

use crate::cache::QrCodeCache;
use crate::config::QrCodeConfig;
use crate::enums::{ErrorCorrectionLevel, EyeStyle, Format, Style};
use crate::error::QrCodeError;
use crate::result::QrCodeResult;

/// Immutable, cloneable QR code builder and generator.
///
/// Every configuration method returns a cloned [`QrCode`] with the updated setting so a shared
/// base instance (for example, injected from Laravel's service container) never leaks state
/// between requests.
#[derive(Debug, Clone, Default)]
pub struct QrCode {
    config: QrCodeConfig,
    pending_error: Option<QrCodeError>,
}

impl QrCode {
    /// Creates a new [`QrCode`] generator with default configuration.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a generator seeded from an existing [`QrCodeConfig`].
    #[must_use]
    pub const fn from_config(config: QrCodeConfig) -> Self {
        Self {
            config,
            pending_error: None,
        }
    }

    /// Creates a generator with the given pixel size.
    #[must_use]
    pub fn with_size(size: u32) -> Self {
        Self::new().size(size)
    }

    /// Creates a generator with the given output [`Format`].
    #[must_use]
    pub fn with_format(format: Format) -> Self {
        Self::new().format(format)
    }

    /// Generates an SVG QR code for `text` using default settings in a single call.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError`] if encoding fails.
    pub fn quick(text: impl AsRef<str>) -> Result<QrCodeResult, QrCodeError> {
        Self::new().generate(text)
    }

    /// Returns a reference to the underlying [`QrCodeConfig`].
    #[must_use]
    pub const fn config(&self) -> &QrCodeConfig {
        &self.config
    }

    /// Sets the output width and height in pixels (`size > 0`).
    #[must_use]
    pub fn size(&self, size: u32) -> Self {
        let mut next = self.clone();
        if size == 0 {
            next.record_error(QrCodeError::InvalidSize(size));
        } else {
            next.config.size = size;
        }
        next
    }

    /// Sets the quiet-zone margin in modules.
    #[must_use]
    pub fn margin(&self, margin: u32) -> Self {
        let mut next = self.clone();
        next.config.margin = margin;
        next
    }

    /// Sets the output [`Format`].
    #[must_use]
    pub fn format(&self, format: Format) -> Self {
        let mut next = self.clone();
        next.config.format = format;
        next
    }

    /// Sets the QR [`ErrorCorrectionLevel`].
    #[must_use]
    pub fn error_correction(&self, level: ErrorCorrectionLevel) -> Self {
        let mut next = self.clone();
        next.config.error_correction = level;
        next
    }

    /// Sets the data module [`Style`] and optional scale factor `(0.0, 1.0]`.
    #[must_use]
    pub fn style(&self, style: Style, style_size: Option<f32>) -> Self {
        let mut next = self.clone();
        next.config.style = style;
        if let Some(scale) = style_size {
            if !scale.is_finite() || scale <= 0.0 || scale > 1.0 {
                next.record_error(QrCodeError::InvalidStyleSize(scale));
            } else {
                next.config.style_size = scale;
            }
        }
        next
    }

    /// Sets the corner finder pattern [`EyeStyle`].
    #[must_use]
    pub fn eye(&self, style: EyeStyle) -> Self {
        let mut next = self.clone();
        next.config.eye_style = style;
        next
    }

    /// Sets a separate inner eye [`EyeStyle`] for composite corner eyes.
    #[must_use]
    pub fn internal_eye(&self, style: EyeStyle) -> Self {
        let mut next = self.clone();
        next.config.internal_eye_style = Some(style);
        next
    }

    /// Generates a QR code for the given string payload.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError`] if configuration validation, encoding, or rendering fails.
    pub fn generate(&self, text: impl AsRef<str>) -> Result<QrCodeResult, QrCodeError> {
        self.validate_pending_error()?;
        QrCodeCache::global().get_or_render(&self.config, text.as_ref())
    }

    /// Generates a QR code for `text` and saves it directly to `path`.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError`] if generation or writing to `path` fails.
    pub fn generate_to_file(
        &self,
        text: impl AsRef<str>,
        path: impl AsRef<Path>,
    ) -> Result<QrCodeResult, QrCodeError> {
        let result = self.generate(text)?;
        result.save_to_file(path)?;
        Ok(result)
    }

    pub(super) fn record_error(&mut self, err: QrCodeError) {
        if self.pending_error.is_none() {
            self.pending_error = Some(err);
        }
    }

    pub(crate) fn validate_pending_error(&self) -> Result<(), QrCodeError> {
        match &self.pending_error {
            Some(err) => Err(err.clone()),
            None => Ok(()),
        }
    }
}
