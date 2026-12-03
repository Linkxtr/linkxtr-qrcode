use std::fmt::Write as _;

use crate::colors::Rgb;
use crate::config::QrCodeConfig;
use crate::enums::EyeStyle;

/// Renders the three corner finder patterns (top-left=0, bottom-left=1, top-right=2).
pub(crate) fn write_eyes(
    out: &mut String,
    width: usize,
    config: &QrCodeConfig,
    default_fill: &str,
) {
    let positions = [
        (0usize, 0usize, 0usize),
        (0usize, width - 7, 1usize),
        (width - 7, 0usize, 2usize),
    ];

    let outer_style = config.eye_style;
    let inner_style = config.internal_eye_style.unwrap_or(outer_style);

    for (ox, oy, idx) in positions {
        let (outer_fill, inner_fill) = match config.eye_colors[idx] {
            Some(ec) => (
                rgb_fill_attr(ec.outer),
                rgb_fill_attr(ec.inner.unwrap_or(ec.outer)),
            ),
            None => (default_fill.to_owned(), default_fill.to_owned()),
        };

        write_eye_outer(out, ox as f64, oy as f64, outer_style, &outer_fill);
        write_eye_inner(out, ox as f64, oy as f64, inner_style, &inner_fill);
    }
}

pub(crate) fn rgb_fill_attr(rgb: Rgb) -> String {
    if rgb.a >= 100 {
        format!(r#"fill="{}""#, rgb.to_hex())
    } else {
        let opacity = f64::from(rgb.a) / 100.0;
        format!(r#"fill="{}" fill-opacity="{opacity:.3}""#, rgb.to_hex())
    }
}

fn write_eye_outer(out: &mut String, ox: f64, oy: f64, style: EyeStyle, fill_attr: &str) {
    match style {
        EyeStyle::Square => {
            let _ = write!(
                out,
                r#"<path fill-rule="evenodd" d="M{ox} {oy}h7v7h-7z M{} {}v5h5v-5z" {fill_attr}/>"#,
                ox + 1.0,
                oy + 1.0,
            );
        }
        EyeStyle::Circle => {
            let cx = ox + 3.5;
            let cy = oy + 3.5;
            let _ = write!(
                out,
                r#"<path fill-rule="evenodd" d="{}{}" {fill_attr}/>"#,
                circle_path(cx, cy, 3.5),
                circle_path(cx, cy, 2.5),
            );
        }
        EyeStyle::Rounded => {
            let _ = write!(
                out,
                r#"<path fill-rule="evenodd" d="{}{}" {fill_attr}/>"#,
                rounded_rect_path(ox, oy, 7.0, 1.75),
                rounded_rect_path(ox + 1.0, oy + 1.0, 5.0, 1.1),
            );
        }
    }
}

fn write_eye_inner(out: &mut String, ox: f64, oy: f64, style: EyeStyle, fill_attr: &str) {
    match style {
        EyeStyle::Square => {
            let _ = write!(
                out,
                r#"<rect x="{}" y="{}" width="3" height="3" {fill_attr}/>"#,
                ox + 2.0,
                oy + 2.0,
            );
        }
        EyeStyle::Circle => {
            let _ = write!(
                out,
                r#"<circle cx="{}" cy="{}" r="1.5" {fill_attr}/>"#,
                ox + 3.5,
                oy + 3.5,
            );
        }
        EyeStyle::Rounded => {
            let _ = write!(
                out,
                r#"<rect x="{}" y="{}" width="3" height="3" rx="0.85" ry="0.85" {fill_attr}/>"#,
                ox + 2.0,
                oy + 2.0,
            );
        }
    }
}

fn circle_path(cx: f64, cy: f64, r: f64) -> String {
    format!(
        "M{} {}a{r} {r} 0 1 0 {} 0a{r} {r} 0 1 0 {} 0Z",
        cx - r,
        cy,
        2.0 * r,
        -2.0 * r,
    )
}

fn rounded_rect_path(x: f64, y: f64, size: f64, r: f64) -> String {
    let straight = size - 2.0 * r;
    format!(
        "M{} {}h{straight}a{r} {r} 0 0 1 {r} {r}v{straight}a{r} {r} 0 0 1 -{r} {r}h-{straight}a{r} {r} 0 0 1 -{r} -{r}v-{straight}a{r} {r} 0 0 1 {r} -{r}Z",
        x + r,
        y,
    )
}
