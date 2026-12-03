use serde::{Deserialize, Serialize};

use crate::colors::Rgb;
use crate::error::QrCodeError;

/// A CMYK color with channels in `0..=100` and alpha in `0..=100`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Cmyk {
    /// Cyan percentage (`0..=100`).
    pub c: u8,
    /// Magenta percentage (`0..=100`).
    pub m: u8,
    /// Yellow percentage (`0..=100`).
    pub y: u8,
    /// Black (key) percentage (`0..=100`).
    pub k: u8,
    /// Alpha percentage (`0..=100`, default `100`).
    pub a: u8,
}

impl Cmyk {
    /// Creates an opaque CMYK color, validating each channel is in `0..=100`.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidColorChannel`] if any channel exceeds `100`.
    pub fn new(c: u8, m: u8, y: u8, k: u8) -> Result<Self, QrCodeError> {
        Self::with_alpha(c, m, y, k, 100)
    }

    /// Creates a CMYK color with alpha (`0..=100`).
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidColorChannel`] if any channel or alpha exceeds `100`.
    pub fn with_alpha(c: u8, m: u8, y: u8, k: u8, a: u8) -> Result<Self, QrCodeError> {
        validate_pct(c, "Cyan")?;
        validate_pct(m, "Magenta")?;
        validate_pct(y, "Yellow")?;
        validate_pct(k, "Black")?;
        validate_pct(a, "Alpha")?;
        Ok(Self { c, m, y, k, a })
    }

    /// Converts this CMYK color into [`Rgb`].
    #[must_use]
    pub fn to_rgb(self) -> Rgb {
        let c = f64::from(self.c) / 100.0;
        let m = f64::from(self.m) / 100.0;
        let y = f64::from(self.y) / 100.0;
        let k = f64::from(self.k) / 100.0;

        Rgb {
            r: (255.0 * (1.0 - c) * (1.0 - k)).round() as u8,
            g: (255.0 * (1.0 - m) * (1.0 - k)).round() as u8,
            b: (255.0 * (1.0 - y) * (1.0 - k)).round() as u8,
            a: self.a,
        }
    }

    /// Converts this CMYK color into [`Gray`].
    #[must_use]
    pub fn to_gray(self) -> Gray {
        self.to_rgb().to_gray()
    }
}

/// A grayscale color (`0` = black, `100` = white) with alpha in `0..=100`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Gray {
    /// Grayscale percentage (`0..=100`, where `0` is black and `100` is white).
    pub value: u8,
    /// Alpha percentage (`0..=100`, default `100`).
    pub a: u8,
}

impl Gray {
    /// Creates an opaque grayscale color, validating `value <= 100`.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidColorChannel`] if `value > 100`.
    pub fn new(value: u8) -> Result<Self, QrCodeError> {
        Self::with_alpha(value, 100)
    }

    /// Creates a grayscale color with alpha (`0..=100`).
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidColorChannel`] if `value > 100` or `a > 100`.
    pub fn with_alpha(value: u8, a: u8) -> Result<Self, QrCodeError> {
        validate_pct(value, "Gray")?;
        validate_pct(a, "Alpha")?;
        Ok(Self { value, a })
    }

    /// Converts this grayscale value into [`Rgb`].
    #[must_use]
    pub fn to_rgb(self) -> Rgb {
        let v = ((f64::from(self.value) / 100.0) * 255.0).round() as u8;
        Rgb {
            r: v,
            g: v,
            b: v,
            a: self.a,
        }
    }

    /// Converts this grayscale value into [`Cmyk`].
    #[must_use]
    pub const fn to_cmyk(self) -> Cmyk {
        Cmyk {
            c: 0,
            m: 0,
            y: 0,
            k: 100 - self.value,
            a: self.a,
        }
    }
}

const fn validate_pct(value: u8, channel: &'static str) -> Result<(), QrCodeError> {
    if value > 100 {
        return Err(QrCodeError::InvalidColorChannel {
            channel,
            min: 0,
            max: 100,
            value: value as i32,
        });
    }
    Ok(())
}
