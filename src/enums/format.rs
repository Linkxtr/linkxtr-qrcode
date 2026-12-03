use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::QrCodeError;

/// Output image format for generated QR codes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    /// Scalable Vector Graphics (default).
    #[default]
    Svg,
    /// Portable Network Graphics.
    Png,
    /// Encapsulated PostScript (`%!PS-Adobe-3.0 EPSF-3.0`).
    Eps,
    /// WebP raster format.
    Webp,
    /// JPEG raster format.
    Jpeg,
    /// Windows Bitmap raster format.
    Bmp,
}

impl Format {
    /// Returns the lowercase canonical string representation.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Svg => "svg",
            Self::Png => "png",
            Self::Eps => "eps",
            Self::Webp => "webp",
            Self::Jpeg => "jpeg",
            Self::Bmp => "bmp",
        }
    }

    /// Returns the HTTP `Content-Type` MIME type for this format.
    #[must_use]
    pub const fn mime_type(self) -> &'static str {
        match self {
            Self::Svg => "image/svg+xml",
            Self::Png => "image/png",
            Self::Eps => "application/postscript",
            Self::Webp => "image/webp",
            Self::Jpeg => "image/jpeg",
            Self::Bmp => "image/bmp",
        }
    }
}

impl fmt::Display for Format {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Format {
    type Err = QrCodeError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "svg" => Ok(Self::Svg),
            "png" => Ok(Self::Png),
            "eps" => Ok(Self::Eps),
            "webp" => Ok(Self::Webp),
            "jpeg" | "jpg" => Ok(Self::Jpeg),
            "bmp" => Ok(Self::Bmp),
            _ => Err(QrCodeError::InvalidFormat(value.to_owned())),
        }
    }
}

/// QR error correction level controlling redundancy capacity.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ErrorCorrectionLevel {
    /// ~7% recovery capacity (default).
    #[default]
    Low,
    /// ~15% recovery capacity.
    Medium,
    /// ~25% recovery capacity.
    Quartile,
    /// ~30% recovery capacity (recommended when merging a center logo).
    High,
}

impl ErrorCorrectionLevel {
    /// Returns the single-letter standard QR code designation (`"L"`, `"M"`, `"Q"`, `"H"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Low => "L",
            Self::Medium => "M",
            Self::Quartile => "Q",
            Self::High => "H",
        }
    }

    /// Converts to the underlying `qrcode::EcLevel`.
    #[must_use]
    pub const fn to_ec_level(self) -> qrcode::EcLevel {
        match self {
            Self::Low => qrcode::EcLevel::L,
            Self::Medium => qrcode::EcLevel::M,
            Self::Quartile => qrcode::EcLevel::Q,
            Self::High => qrcode::EcLevel::H,
        }
    }
}

impl fmt::Display for ErrorCorrectionLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ErrorCorrectionLevel {
    type Err = QrCodeError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_uppercase().as_str() {
            "L" | "LOW" => Ok(Self::Low),
            "M" | "MEDIUM" => Ok(Self::Medium),
            "Q" | "QUARTILE" => Ok(Self::Quartile),
            "H" | "HIGH" => Ok(Self::High),
            _ => Err(QrCodeError::InvalidErrorCorrection(value.to_owned())),
        }
    }
}
