//! Styled SVG QR code renderer supporting modules, eyes, gradients, and center logo overlays.

use std::fmt::Write as _;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use crate::colors::Rgb;
use crate::config::{GradientConfig, QrCodeConfig};
use crate::enums::{GradientType, Style};
use crate::error::QrCodeError;
use crate::renderers::QrMatrix;
use crate::renderers::merge_image::inspect_merge_logo;
use crate::renderers::svg_eyes::{rgb_fill_attr, write_eyes};

/// Renders a [`QrMatrix`] as a complete SVG document string.
///
/// # Errors
///
/// Returns [`QrCodeError`] if logo merge configuration is invalid.
pub fn render_svg(matrix: &QrMatrix, config: &QrCodeConfig) -> Result<String, QrCodeError> {
    let size = config.size;
    let total_modules = matrix.width + 2 * config.margin as usize;
    let scale = f64::from(size) / total_modules as f64;

    let mut out = String::with_capacity(4096);
    let _ = write!(
        out,
        r#"<?xml version="1.0" encoding="UTF-8"?><svg xmlns="http://www.w3.org/2000/svg" version="1.1" width="{size}" height="{size}" viewBox="0 0 {size} {size}">"#,
    );

    let bg = config.background_color.to_rgb();
    if bg.a > 0 {
        let _ = write!(
            out,
            r#"<rect x="0" y="0" width="{size}" height="{size}" {}/>"#,
            rgb_fill_attr(bg),
        );
    }

    let _ = write!(
        out,
        r#"<g transform="scale({scale:.6})"><g transform="translate({},{})">"#,
        config.margin, config.margin,
    );

    let default_fill = match config.gradient {
        Some(grad) => {
            write_gradient_defs(&mut out, matrix.width, grad);
            r#"fill="url(#qr-grad)""#.to_owned()
        }
        None => rgb_fill_attr(config.color.to_rgb()),
    };

    write_eyes(&mut out, matrix.width, config, &default_fill);
    write_modules(&mut out, matrix, config, &default_fill);
    out.push_str("</g></g>");

    if let Some(merge) = &config.merge {
        let logo = inspect_merge_logo(merge, size)?;
        let encoded = STANDARD.encode(&merge.data);
        let _ = write!(
            out,
            r#"<image x="{:.4}" y="{:.4}" width="{:.4}" height="{:.4}" href="data:{};base64,{encoded}"/>"#,
            logo.x, logo.y, logo.target_width, logo.target_height, logo.mime_type,
        );
    }

    out.push_str("</svg>");
    Ok(out)
}

fn write_gradient_defs(out: &mut String, width: usize, grad: GradientConfig) {
    let w = width as f64;
    let half = w / 2.0;
    out.push_str("<defs>");
    match grad.gradient_type {
        GradientType::Vertical => {
            let _ = write!(
                out,
                r#"<linearGradient id="qr-grad" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="0" y2="{w}">"#,
            );
            write_gradient_stops(out, grad.start, grad.end);
            out.push_str("</linearGradient>");
        }
        GradientType::Horizontal => {
            let _ = write!(
                out,
                r#"<linearGradient id="qr-grad" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="{w}" y2="0">"#,
            );
            write_gradient_stops(out, grad.start, grad.end);
            out.push_str("</linearGradient>");
        }
        GradientType::Diagonal => {
            let _ = write!(
                out,
                r#"<linearGradient id="qr-grad" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="{w}" y2="{w}">"#,
            );
            write_gradient_stops(out, grad.start, grad.end);
            out.push_str("</linearGradient>");
        }
        GradientType::InverseDiagonal => {
            let _ = write!(
                out,
                r#"<linearGradient id="qr-grad" gradientUnits="userSpaceOnUse" x1="0" y1="{w}" x2="{w}" y2="0">"#,
            );
            write_gradient_stops(out, grad.start, grad.end);
            out.push_str("</linearGradient>");
        }
        GradientType::Radial => {
            let _ = write!(
                out,
                r#"<radialGradient id="qr-grad" gradientUnits="userSpaceOnUse" cx="{half}" cy="{half}" r="{half}">"#,
            );
            write_gradient_stops(out, grad.start, grad.end);
            out.push_str("</radialGradient>");
        }
    }
    out.push_str("</defs>");
}

fn write_gradient_stops(out: &mut String, start: Rgb, end: Rgb) {
    write_stop(out, "0%", start);
    write_stop(out, "100%", end);
}

fn write_stop(out: &mut String, offset: &str, rgb: Rgb) {
    if rgb.a >= 100 {
        let _ = write!(
            out,
            r#"<stop offset="{offset}" stop-color="{}"/>"#,
            rgb.to_hex()
        );
    } else {
        let opacity = f64::from(rgb.a) / 100.0;
        let _ = write!(
            out,
            r#"<stop offset="{offset}" stop-color="{}" stop-opacity="{opacity:.3}"/>"#,
            rgb.to_hex(),
        );
    }
}

fn write_modules(out: &mut String, matrix: &QrMatrix, config: &QrCodeConfig, fill_attr: &str) {
    match config.style {
        Style::Square => {
            let mut path_data = String::new();
            for y in 0..matrix.width {
                for x in 0..matrix.width {
                    if !matrix.is_finder(x, y) && matrix.is_dark(x, y) {
                        let _ = write!(path_data, "M{x} {y}h1v1h-1z");
                    }
                }
            }
            let _ = write!(out, r#"<path d="{path_data}" {fill_attr}/>"#);
        }
        Style::Dot => {
            let r = (f64::from(config.style_size) * 0.5).clamp(0.15, 0.5);
            let _ = write!(out, "<g {fill_attr}>");
            for y in 0..matrix.width {
                for x in 0..matrix.width {
                    if !matrix.is_finder(x, y) && matrix.is_dark(x, y) {
                        let _ = write!(
                            out,
                            r#"<circle cx="{}" cy="{}" r="{r:.3}"/>"#,
                            x as f64 + 0.5,
                            y as f64 + 0.5,
                        );
                    }
                }
            }
            out.push_str("</g>");
        }
        Style::Round => {
            let rx = (f64::from(config.style_size) * 0.5).clamp(0.05, 0.5);
            let _ = write!(out, "<g {fill_attr}>");
            for y in 0..matrix.width {
                for x in 0..matrix.width {
                    if !matrix.is_finder(x, y) && matrix.is_dark(x, y) {
                        let _ = write!(
                            out,
                            r#"<rect x="{x}" y="{y}" width="1" height="1" rx="{rx:.3}" ry="{rx:.3}"/>"#,
                        );
                    }
                }
            }
            out.push_str("</g>");
        }
    }
}
