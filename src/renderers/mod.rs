//! QR code matrix encoding and SVG, raster (PNG/WebP/JPEG/BMP), and EPS renderers.

pub mod eps;
pub(crate) mod merge_image;
pub mod raster;
pub mod svg;
mod svg_eyes;

use qrcode::Color;

use crate::config::QrCodeConfig;
use crate::enums::{ErrorCorrectionLevel, Format};
use crate::error::QrCodeError;
use crate::result::QrCodeResult;

/// Pure module-level QR matrix decoupled from the underlying encoder crate.
#[derive(Debug, Clone)]
pub struct QrMatrix {
    /// Number of modules per side (without quiet-zone margin).
    pub width: usize,
    modules: Vec<bool>,
}

impl QrMatrix {
    /// Returns `true` when the module at `(x, y)` is dark.
    #[must_use]
    pub fn is_dark(&self, x: usize, y: usize) -> bool {
        self.modules
            .get(y * self.width + x)
            .copied()
            .unwrap_or(false)
    }

    /// Returns `true` if `(x, y)` lies inside one of the three 7x7 corner finder patterns.
    #[must_use]
    pub const fn is_finder(&self, x: usize, y: usize) -> bool {
        let w = self.width;
        let top_left = x < 7 && y < 7;
        let bottom_left = x < 7 && y >= w.saturating_sub(7);
        let top_right = x >= w.saturating_sub(7) && y < 7;
        top_left || bottom_left || top_right
    }
}

/// Encodes `payload` into a [`QrMatrix`] at the requested [`ErrorCorrectionLevel`].
///
/// # Errors
///
/// Returns [`QrCodeError::GenerationFailed`] if the payload cannot be encoded.
pub fn encode_matrix(payload: &str, ec: ErrorCorrectionLevel) -> Result<QrMatrix, QrCodeError> {
    let code = qrcode::QrCode::with_error_correction_level(payload.as_bytes(), ec.to_ec_level())
        .map_err(|err| QrCodeError::GenerationFailed(err.to_string()))?;

    let width = code.width();
    let modules = code
        .into_colors()
        .into_iter()
        .map(|c| c == Color::Dark)
        .collect();

    Ok(QrMatrix { width, modules })
}

/// Renders `payload` according to `config` into a [`QrCodeResult`].
///
/// # Errors
///
/// Returns [`QrCodeError`] if configuration validation, matrix encoding, or rendering fails.
pub fn render(config: &QrCodeConfig, payload: &str) -> Result<QrCodeResult, QrCodeError> {
    if config.size == 0 {
        return Err(QrCodeError::InvalidSize(config.size));
    }
    if config.style_size <= 0.0 || config.style_size > 1.0 || !config.style_size.is_finite() {
        return Err(QrCodeError::InvalidStyleSize(config.style_size));
    }

    let matrix = encode_matrix(payload, config.error_correction)?;

    match config.format {
        Format::Svg => {
            let content = svg::render_svg(&matrix, config)?;
            Ok(QrCodeResult::new(content.into_bytes(), Format::Svg))
        }
        Format::Png | Format::Webp | Format::Jpeg | Format::Bmp => {
            let bytes = raster::render_raster(&matrix, config, config.format)?;
            Ok(QrCodeResult::new(bytes, config.format))
        }
        Format::Eps => {
            let content = eps::render_eps(&matrix, config)?;
            Ok(QrCodeResult::new(content.into_bytes(), Format::Eps))
        }
    }
}
