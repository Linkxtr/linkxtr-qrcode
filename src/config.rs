//! Configuration DTO for QR code generation, styling, logo merging, and caching.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::colors::{ColorValue, Rgb};
use crate::enums::{ColorModel, ErrorCorrectionLevel, EyeStyle, Format, GradientType, Style};

/// Gradient configuration applied across QR code foreground modules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GradientConfig {
    /// Starting color of the gradient.
    pub start: Rgb,
    /// Ending color of the gradient.
    pub end: Rgb,
    /// Gradient geometry/direction.
    pub gradient_type: GradientType,
}

/// Custom color override for a single corner finder eye (`0`, `1`, or `2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EyeColorConfig {
    /// Outer 7x7 ring color (also used for the inner 3x3 eye if `inner` is `None`).
    pub outer: Rgb,
    /// Optional inner 3x3 square/dot color override.
    pub inner: Option<Rgb>,
}

/// Center logo overlay configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MergeConfig {
    /// Raw image bytes (PNG, JPEG, WebP, BMP, or GIF).
    pub data: Vec<u8>,
    /// Fraction of QR code width/height covered by the logo (`0.01..=0.50`).
    pub percentage: f32,
}

/// Immutable-friendly configuration for generating a QR code.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QrCodeConfig {
    /// Output size in pixels (default: `200`).
    pub size: u32,
    /// Quiet-zone margin in modules (default: `1`).
    pub margin: u32,
    /// Output format (default: [`Format::Svg`]).
    pub format: Format,
    /// Error correction level (default: [`ErrorCorrectionLevel::Low`]).
    pub error_correction: ErrorCorrectionLevel,
    /// Data module shape (default: [`Style::Square`]).
    pub style: Style,
    /// Scale factor for `Dot` and `Round` module styles in `(0.0, 1.0]` (default: `0.5`).
    pub style_size: f32,
    /// Outer corner eye style (default: [`EyeStyle::Square`]).
    pub eye_style: EyeStyle,
    /// Optional separate inner corner eye style.
    pub internal_eye_style: Option<EyeStyle>,
    /// Foreground color (default: black `#000000`).
    pub color: ColorValue,
    /// Background color (default: white `#ffffff`).
    pub background_color: ColorValue,
    /// Optional foreground gradient.
    pub gradient: Option<GradientConfig>,
    /// Optional per-eye color overrides: `[top_left, bottom_left, top_right]`.
    pub eye_colors: [Option<EyeColorConfig>; 3],
    /// Active color model for color/EPS rendering (default: [`ColorModel::Rgb`]).
    pub color_model: ColorModel,
    /// Optional centered logo overlay.
    pub merge: Option<MergeConfig>,
    /// Optional cache TTL when caching is enabled.
    pub cache_ttl: Option<Duration>,
    /// Whether generated QR codes are cached in memory.
    pub cache_enabled: bool,
    /// Optional Laravel cache store name (uses default store when `None`).
    pub cache_store: Option<String>,
}

impl Default for QrCodeConfig {
    fn default() -> Self {
        Self {
            size: 200,
            margin: 1,
            format: Format::Svg,
            error_correction: ErrorCorrectionLevel::Low,
            style: Style::Square,
            style_size: 0.5,
            eye_style: EyeStyle::Square,
            internal_eye_style: None,
            color: ColorValue::Rgb(Rgb::new(0, 0, 0)),
            background_color: ColorValue::Rgb(Rgb::new(255, 255, 255)),
            gradient: None,
            eye_colors: [None, None, None],
            color_model: ColorModel::Rgb,
            merge: None,
            cache_ttl: None,
            cache_enabled: false,
            cache_store: None,
        }
    }
}
