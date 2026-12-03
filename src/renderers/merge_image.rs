use image::{DynamicImage, ImageFormat};

use crate::config::MergeConfig;
use crate::error::QrCodeError;

/// Decoded logo image dimensions, MIME type, and placement box.
pub struct InspectedMergeLogo {
    /// Decoded image pixels for EPS/raster operations.
    pub image: DynamicImage,
    /// Original image MIME type (for SVG `data:` URI embedding).
    pub mime_type: &'static str,
    /// Target width in canvas coordinates.
    pub target_width: f64,
    /// Target height in canvas coordinates.
    pub target_height: f64,
    /// Centered X offset in canvas coordinates.
    pub x: f64,
    /// Centered Y offset in canvas coordinates.
    pub y: f64,
}

/// Validates and inspects a [`MergeConfig`] logo against a square canvas of `canvas_size`.
///
/// # Errors
///
/// Returns [`QrCodeError::InvalidMergePercentage`] or [`QrCodeError::InvalidMergeImage`].
pub fn inspect_merge_logo(
    merge: &MergeConfig,
    canvas_size: u32,
) -> Result<InspectedMergeLogo, QrCodeError> {
    if !merge.percentage.is_finite() || merge.percentage < 0.01 || merge.percentage > 0.50 {
        return Err(QrCodeError::InvalidMergePercentage(merge.percentage));
    }

    let format = image::guess_format(&merge.data).map_err(|err| {
        QrCodeError::InvalidMergeImage(format!("unrecognized raster image format: {err}"))
    })?;

    let mime_type = match format {
        ImageFormat::Png => "image/png",
        ImageFormat::Jpeg => "image/jpeg",
        ImageFormat::WebP => "image/webp",
        ImageFormat::Bmp => "image/bmp",
        ImageFormat::Gif => "image/gif",
        other => {
            return Err(QrCodeError::InvalidMergeImage(format!(
                "unsupported merge image format: {other:?}"
            )));
        }
    };

    let decoded = image::load_from_memory_with_format(&merge.data, format)
        .map_err(|err| QrCodeError::InvalidMergeImage(err.to_string()))?;

    let logo_w = f64::from(decoded.width());
    let logo_h = f64::from(decoded.height());
    if logo_w <= 0.0 || logo_h <= 0.0 {
        return Err(QrCodeError::InvalidMergeImage(
            "merge image has zero dimensions".to_owned(),
        ));
    }

    let canvas = f64::from(canvas_size);
    let box_size = canvas * f64::from(merge.percentage);
    let scale = (box_size / logo_w).min(box_size / logo_h);
    let target_width = (logo_w * scale).max(1.0);
    let target_height = (logo_h * scale).max(1.0);

    Ok(InspectedMergeLogo {
        image: decoded,
        mime_type,
        target_width,
        target_height,
        x: (canvas - target_width) / 2.0,
        y: (canvas - target_height) / 2.0,
    })
}
