//! Raster QR code renderer powered by `resvg` and `image` (PNG, WebP, JPEG, BMP).

use std::io::Cursor;

use image::{DynamicImage, ImageFormat, RgbaImage};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Resolvers, Tree};

use crate::config::QrCodeConfig;
use crate::enums::Format;
use crate::error::QrCodeError;
use crate::renderers::QrMatrix;
use crate::renderers::svg::render_svg;

/// Renders a [`QrMatrix`] to raster image bytes in the requested [`Format`].
///
/// # Errors
///
/// Returns [`QrCodeError::RenderFailed`] if SVG rasterization or image encoding fails.
pub fn render_raster(
    matrix: &QrMatrix,
    config: &QrCodeConfig,
    format: Format,
) -> Result<Vec<u8>, QrCodeError> {
    let svg = render_svg(matrix, config)?;
    let tree = Tree::from_str(&svg, &Options::default(), &Resolvers::default()).map_err(|err| {
        QrCodeError::RenderFailed(format!("failed to parse generated SVG: {err}"))
    })?;

    let size = config.size;
    let mut pixmap = Pixmap::new(size, size).ok_or_else(|| {
        QrCodeError::RenderFailed(format!("invalid raster dimensions {size}x{size}"))
    })?;

    resvg::render(&tree, Transform::identity(), &mut pixmap.as_mut());

    let rgba_bytes = pixmap.take_demultiplied();
    let rgba = RgbaImage::from_raw(size, size, rgba_bytes)
        .ok_or_else(|| QrCodeError::RenderFailed("pixel buffer size mismatch".to_owned()))?;

    encode_image(rgba, format)
}

fn encode_image(rgba: RgbaImage, format: Format) -> Result<Vec<u8>, QrCodeError> {
    let mut out = Vec::new();
    let mut cursor = Cursor::new(&mut out);

    match format {
        Format::Png => {
            DynamicImage::ImageRgba8(rgba)
                .write_to(&mut cursor, ImageFormat::Png)
                .map_err(|err| QrCodeError::RenderFailed(err.to_string()))?;
        }
        Format::Webp => {
            DynamicImage::ImageRgba8(rgba)
                .write_to(&mut cursor, ImageFormat::WebP)
                .map_err(|err| QrCodeError::RenderFailed(err.to_string()))?;
        }
        Format::Jpeg => {
            let rgb = DynamicImage::ImageRgba8(flatten_alpha_over_white(rgba)).into_rgb8();
            DynamicImage::ImageRgb8(rgb)
                .write_to(&mut cursor, ImageFormat::Jpeg)
                .map_err(|err| QrCodeError::RenderFailed(err.to_string()))?;
        }
        Format::Bmp => {
            let rgb = DynamicImage::ImageRgba8(flatten_alpha_over_white(rgba)).into_rgb8();
            DynamicImage::ImageRgb8(rgb)
                .write_to(&mut cursor, ImageFormat::Bmp)
                .map_err(|err| QrCodeError::RenderFailed(err.to_string()))?;
        }
        Format::Svg | Format::Eps => {
            return Err(QrCodeError::RenderFailed(format!(
                "format `{format}` is not a raster format"
            )));
        }
    }

    Ok(out)
}

fn flatten_alpha_over_white(mut rgba: RgbaImage) -> RgbaImage {
    for pixel in rgba.pixels_mut() {
        let a = u16::from(pixel[3]);
        if a < 255 {
            let inv = 255 - a;
            pixel[0] = ((u16::from(pixel[0]) * a + 255 * inv) / 255) as u8;
            pixel[1] = ((u16::from(pixel[1]) * a + 255 * inv) / 255) as u8;
            pixel[2] = ((u16::from(pixel[2]) * a + 255 * inv) / 255) as u8;
            pixel[3] = 255;
        }
    }
    rgba
}
