use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::QrCodeError;

/// Visual shape of individual QR data modules.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    /// Classic crisp square modules.
    #[default]
    Square,
    /// Circular dot modules scaled by `style_size`.
    Dot,
    /// Rounded-corner square modules scaled by `style_size`.
    Round,
}

impl Style {
    /// Returns the lowercase style name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Square => "square",
            Self::Dot => "dot",
            Self::Round => "round",
        }
    }
}

impl fmt::Display for Style {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Style {
    type Err = QrCodeError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "square" => Ok(Self::Square),
            "dot" => Ok(Self::Dot),
            "round" => Ok(Self::Round),
            _ => Err(QrCodeError::InvalidStyle(value.to_owned())),
        }
    }
}

/// Visual shape for the three corner finder patterns (eyes).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EyeStyle {
    /// Standard square finder pattern.
    #[default]
    Square,
    /// Circular finder pattern.
    Circle,
    /// Rounded-corner finder pattern.
    Rounded,
}

impl EyeStyle {
    /// Returns the lowercase eye style name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Square => "square",
            Self::Circle => "circle",
            Self::Rounded => "rounded",
        }
    }
}

impl fmt::Display for EyeStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for EyeStyle {
    type Err = QrCodeError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "square" => Ok(Self::Square),
            "circle" => Ok(Self::Circle),
            "rounded" | "pointy" => Ok(Self::Rounded),
            _ => Err(QrCodeError::InvalidEyeStyle(value.to_owned())),
        }
    }
}

/// Direction or geometry for foreground color gradients.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GradientType {
    /// Top-to-bottom linear gradient.
    #[default]
    Vertical,
    /// Left-to-right linear gradient.
    Horizontal,
    /// Top-left to bottom-right linear gradient.
    Diagonal,
    /// Bottom-left to top-right linear gradient.
    InverseDiagonal,
    /// Center-outward radial gradient.
    Radial,
}

impl GradientType {
    /// Returns the snake_case gradient type name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Vertical => "vertical",
            Self::Horizontal => "horizontal",
            Self::Diagonal => "diagonal",
            Self::InverseDiagonal => "inverse_diagonal",
            Self::Radial => "radial",
        }
    }
}

impl fmt::Display for GradientType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for GradientType {
    type Err = QrCodeError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "vertical" => Ok(Self::Vertical),
            "horizontal" => Ok(Self::Horizontal),
            "diagonal" => Ok(Self::Diagonal),
            "inverse_diagonal" | "inverse-diagonal" | "inversediagonal" => {
                Ok(Self::InverseDiagonal)
            }
            "radial" => Ok(Self::Radial),
            _ => Err(QrCodeError::InvalidGradientType(value.to_owned())),
        }
    }
}

/// Color space used for foreground/background color configuration and EPS output.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorModel {
    /// Red, Green, Blue.
    #[default]
    Rgb,
    /// Cyan, Magenta, Yellow, Black (0-100 each).
    Cmyk,
    /// Grayscale (0 = black, 100 = white).
    Gray,
}

impl ColorModel {
    /// Returns the lowercase color model name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Rgb => "rgb",
            Self::Cmyk => "cmyk",
            Self::Gray => "gray",
        }
    }
}

impl fmt::Display for ColorModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ColorModel {
    type Err = QrCodeError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "rgb" => Ok(Self::Rgb),
            "cmyk" => Ok(Self::Cmyk),
            "gray" | "grey" | "grayscale" => Ok(Self::Gray),
            _ => Err(QrCodeError::InvalidColorModel(value.to_owned())),
        }
    }
}
