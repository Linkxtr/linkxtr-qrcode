//! Color value objects (`Rgb`, `Cmyk`, `Gray`, `ColorValue`) and conversions.

mod cmyk_gray;
mod rgb;

pub use cmyk_gray::{Cmyk, Gray};
pub use rgb::Rgb;

use serde::{Deserialize, Serialize};

/// Unified color representation supporting RGB, CMYK, and Grayscale models.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ColorValue {
    /// RGB color (0-255 channels, 0-100 alpha).
    Rgb(Rgb),
    /// CMYK color (0-100 channels, 0-100 alpha).
    Cmyk(Cmyk),
    /// Grayscale color (0 = black, 100 = white, 0-100 alpha).
    Gray(Gray),
}

impl Default for ColorValue {
    fn default() -> Self {
        Self::Rgb(Rgb::new(0, 0, 0))
    }
}

impl ColorValue {
    /// Converts this color value into [`Rgb`].
    #[must_use]
    pub fn to_rgb(self) -> Rgb {
        match self {
            Self::Rgb(rgb) => rgb,
            Self::Cmyk(cmyk) => cmyk.to_rgb(),
            Self::Gray(gray) => gray.to_rgb(),
        }
    }

    /// Converts this color value into [`Cmyk`].
    #[must_use]
    pub fn to_cmyk(self) -> Cmyk {
        match self {
            Self::Rgb(rgb) => rgb.to_cmyk(),
            Self::Cmyk(cmyk) => cmyk,
            Self::Gray(gray) => gray.to_cmyk(),
        }
    }

    /// Converts this color value into [`Gray`].
    #[must_use]
    pub fn to_gray(self) -> Gray {
        match self {
            Self::Rgb(rgb) => rgb.to_gray(),
            Self::Cmyk(cmyk) => cmyk.to_gray(),
            Self::Gray(gray) => gray,
        }
    }

    /// Formats this color as a CSS `rgb(...)` or `rgba(...)` string.
    #[must_use]
    pub fn to_css(self) -> String {
        self.to_rgb().to_css()
    }

    /// Returns the alpha channel in `0..=100`.
    #[must_use]
    pub const fn alpha(self) -> u8 {
        match self {
            Self::Rgb(rgb) => rgb.a,
            Self::Cmyk(cmyk) => cmyk.a,
            Self::Gray(gray) => gray.a,
        }
    }
}

impl From<Rgb> for ColorValue {
    fn from(value: Rgb) -> Self {
        Self::Rgb(value)
    }
}

impl From<Cmyk> for ColorValue {
    fn from(value: Cmyk) -> Self {
        Self::Cmyk(value)
    }
}

impl From<Gray> for ColorValue {
    fn from(value: Gray) -> Self {
        Self::Gray(value)
    }
}
