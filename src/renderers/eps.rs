//! Encapsulated PostScript (`%!PS-Adobe-3.0 EPSF-3.0`) QR code renderer.

use std::fmt::Write as _;

use image::imageops::FilterType;

use crate::colors::ColorValue;
use crate::config::QrCodeConfig;
use crate::enums::ColorModel;
use crate::error::QrCodeError;
use crate::renderers::QrMatrix;
use crate::renderers::merge_image::inspect_merge_logo;

/// Renders a [`QrMatrix`] as an EPS document supporting RGB, CMYK, and Grayscale operators.
///
/// # Errors
///
/// Returns [`QrCodeError`] if logo merge configuration is invalid.
pub fn render_eps(matrix: &QrMatrix, config: &QrCodeConfig) -> Result<String, QrCodeError> {
    let size = config.size;
    let total_modules = matrix.width + 2 * config.margin as usize;
    let scale = f64::from(size) / total_modules as f64;
    let margin = config.margin as f64;

    let mut out = String::with_capacity(4096);
    let _ = writeln!(out, "%!PS-Adobe-3.0 EPSF-3.0");
    let _ = writeln!(out, "%%BoundingBox: 0 0 {size} {size}");
    let _ = writeln!(out, "%%Creator: linkxtr-qrcode");
    let _ = writeln!(out, "%%EndComments");

    write_eps_color(&mut out, config.background_color, config.color_model);
    let _ = writeln!(out, "0 0 {size} {size} rectfill");

    write_eps_color(&mut out, config.color, config.color_model);
    for y in 0..matrix.width {
        for x in 0..matrix.width {
            if !matrix.is_dark(x, y) || matrix.is_finder(x, y) {
                continue;
            }
            let px = (margin + x as f64) * scale;
            let py = f64::from(size) - (margin + y as f64 + 1.0) * scale;
            let _ = writeln!(out, "{px:.3} {py:.3} {scale:.3} {scale:.3} rectfill");
        }
    }

    write_eps_eyes(&mut out, matrix, config, scale, margin);

    if let Some(merge) = &config.merge {
        write_eps_logo(&mut out, merge, size)?;
    }

    let _ = writeln!(out, "showpage");
    let _ = writeln!(out, "%%EOF");
    Ok(out)
}

fn write_eps_eyes(
    out: &mut String,
    matrix: &QrMatrix,
    config: &QrCodeConfig,
    scale: f64,
    margin: f64,
) {
    let w = matrix.width;
    let eyes = [(0usize, 0usize, 0usize), (0, w - 7, 1), (w - 7, 0, 2)];

    for (ox, oy, idx) in eyes {
        let (outer_col, inner_col) = match config.eye_colors[idx] {
            Some(ec) => (
                ColorValue::Rgb(ec.outer),
                ColorValue::Rgb(ec.inner.unwrap_or(ec.outer)),
            ),
            None => (config.color, config.color),
        };

        for dy in 0..7 {
            for dx in 0..7 {
                let x = ox + dx;
                let y = oy + dy;
                if !matrix.is_dark(x, y) {
                    continue;
                }
                let is_inner = (2..=4).contains(&dx) && (2..=4).contains(&dy);
                write_eps_color(
                    out,
                    if is_inner { inner_col } else { outer_col },
                    config.color_model,
                );
                let px = (margin + x as f64) * scale;
                let py = f64::from(config.size) - (margin + y as f64 + 1.0) * scale;
                let _ = writeln!(out, "{px:.3} {py:.3} {scale:.3} {scale:.3} rectfill");
            }
        }
    }
}

fn write_eps_color(out: &mut String, color: ColorValue, model: ColorModel) {
    match model {
        ColorModel::Rgb => {
            let rgb = color.to_rgb();
            let _ = writeln!(
                out,
                "{:.4} {:.4} {:.4} setrgbcolor",
                f64::from(rgb.r) / 255.0,
                f64::from(rgb.g) / 255.0,
                f64::from(rgb.b) / 255.0,
            );
        }
        ColorModel::Cmyk => {
            let cmyk = color.to_cmyk();
            let _ = writeln!(
                out,
                "{:.4} {:.4} {:.4} {:.4} setcmykcolor",
                f64::from(cmyk.c) / 100.0,
                f64::from(cmyk.m) / 100.0,
                f64::from(cmyk.y) / 100.0,
                f64::from(cmyk.k) / 100.0,
            );
        }
        ColorModel::Gray => {
            let gray = color.to_gray();
            let _ = writeln!(out, "{:.4} setgray", f64::from(gray.value) / 100.0);
        }
    }
}

fn write_eps_logo(
    out: &mut String,
    merge: &crate::config::MergeConfig,
    canvas_size: u32,
) -> Result<(), QrCodeError> {
    let logo = inspect_merge_logo(merge, canvas_size)?;
    let w = (logo.target_width.round() as u32).max(1);
    let h = (logo.target_height.round() as u32).max(1);
    let pos_x = ((f64::from(canvas_size) - f64::from(w)) / 2.0).round() as i64;
    let pos_y = ((f64::from(canvas_size) - f64::from(h)) / 2.0).round() as i64;

    let resized = logo
        .image
        .resize_exact(w, h, FilterType::Lanczos3)
        .to_rgb8();
    let hex_data = hex::encode(resized.as_raw());

    let _ = writeln!(out, "gsave");
    let _ = writeln!(out, "{pos_x} {pos_y} translate");
    let _ = writeln!(out, "{w} {h} scale");
    let _ = writeln!(out, "{w} {h} 8 [{w} 0 0 -{h} 0 {h}]");
    let _ = writeln!(
        out,
        "{{currentfile {} string readhexstring pop}} false 3 colorimage",
        w * 3
    );
    for chunk in hex_data.as_bytes().chunks(72) {
        if let Ok(line) = std::str::from_utf8(chunk) {
            let _ = writeln!(out, "{line}");
        }
    }
    let _ = writeln!(out, "grestore");
    Ok(())
}
