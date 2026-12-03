use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::colors::{Cmyk, Gray};
use crate::error::QrCodeError;

/// An RGB color with optional 0-100 alpha transparency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Rgb {
    /// Red channel (`0..=255`).
    pub r: u8,
    /// Green channel (`0..=255`).
    pub g: u8,
    /// Blue channel (`0..=255`).
    pub b: u8,
    /// Alpha percentage (`0..=100`, default `100` = opaque).
    pub a: u8,
}

impl Rgb {
    /// Creates an opaque RGB color (`a = 100`).
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 100 }
    }

    /// Creates an RGB color with an explicit alpha percentage (`0..=100`).
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidColorChannel`] if `a > 100`.
    pub const fn with_alpha(r: u8, g: u8, b: u8, a: u8) -> Result<Self, QrCodeError> {
        if a > 100 {
            return Err(QrCodeError::InvalidColorChannel {
                channel: "Alpha",
                min: 0,
                max: 100,
                value: a as i32,
            });
        }

        Ok(Self { r, g, b, a })
    }

    /// Parses a 3- or 6-character hex string (with or without `#`), such as `"#ff5600"` or `"f50"`.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidHexColor`] if the string is not valid 3- or 6-digit hex.
    pub fn from_hex(hex: &str) -> Result<Self, QrCodeError> {
        let clean = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
        let expanded = match clean.len() {
            3 if clean.bytes().all(|b| b.is_ascii_hexdigit()) => {
                let bytes = clean.as_bytes();
                let mut out = String::with_capacity(6);
                for &b in bytes {
                    let ch = b as char;
                    out.push(ch);
                    out.push(ch);
                }
                out
            }
            6 if clean.bytes().all(|b| b.is_ascii_hexdigit()) => clean.to_owned(),
            _ => return Err(QrCodeError::InvalidHexColor(hex.to_owned())),
        };

        let r = u8::from_str_radix(&expanded[0..2], 16)
            .map_err(|_| QrCodeError::InvalidHexColor(hex.to_owned()))?;
        let g = u8::from_str_radix(&expanded[2..4], 16)
            .map_err(|_| QrCodeError::InvalidHexColor(hex.to_owned()))?;
        let b = u8::from_str_radix(&expanded[4..6], 16)
            .map_err(|_| QrCodeError::InvalidHexColor(hex.to_owned()))?;

        Ok(Self::new(r, g, b))
    }

    /// Parses either a hex color string or a CSV `"r,g,b[,a]"` string.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidHexColor`], [`QrCodeError::InvalidColorFormat`], or
    /// [`QrCodeError::InvalidColorChannel`] if parsing or range validation fails.
    pub fn parse(input: &str) -> Result<Self, QrCodeError> {
        let trimmed = input.trim();
        if trimmed.starts_with('#') || trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Self::from_hex(trimmed);
        }

        if trimmed.contains(',') {
            return Self::from_csv(trimmed);
        }

        Err(QrCodeError::InvalidColorFormat(input.to_owned()))
    }

    /// Parses a comma-separated `"r,g,b"` or `"r,g,b,a"` string.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidColorFormat`] or [`QrCodeError::InvalidColorChannel`].
    pub fn from_csv(csv: &str) -> Result<Self, QrCodeError> {
        let parts: Vec<&str> = csv.split(',').map(str::trim).collect();
        if parts.len() != 3 && parts.len() != 4 {
            return Err(QrCodeError::InvalidColorFormat(csv.to_owned()));
        }

        let r = parse_channel(parts[0], "Red", 255)?;
        let g = parse_channel(parts[1], "Green", 255)?;
        let b = parse_channel(parts[2], "Blue", 255)?;
        let a = match parts.get(3) {
            Some(alpha) => parse_channel(alpha, "Alpha", 100)?,
            None => 100,
        };

        Self::with_alpha(r, g, b, a)
    }

    /// Formats as lowercase `#rrggbb`.
    #[must_use]
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// Formats as CSS `rgb(r, g, b)` when opaque, or `rgba(r, g, b, alpha)` when translucent.
    #[must_use]
    pub fn to_css(self) -> String {
        if self.a >= 100 {
            format!("rgb({}, {}, {})", self.r, self.g, self.b)
        } else {
            let alpha = f64::from(self.a) / 100.0;
            format!("rgba({}, {}, {}, {alpha:.2})", self.r, self.g, self.b)
        }
    }

    /// Converts to [`Cmyk`].
    #[must_use]
    pub fn to_cmyk(self) -> Cmyk {
        if self.r == 0 && self.g == 0 && self.b == 0 {
            return Cmyk {
                c: 0,
                m: 0,
                y: 0,
                k: 100,
                a: self.a,
            };
        }

        let c = 1.0 - f64::from(self.r) / 255.0;
        let m = 1.0 - f64::from(self.g) / 255.0;
        let y = 1.0 - f64::from(self.b) / 255.0;
        let k = c.min(m).min(y);

        Cmyk {
            c: (100.0 * (c - k) / (1.0 - k)).round() as u8,
            m: (100.0 * (m - k) / (1.0 - k)).round() as u8,
            y: (100.0 * (y - k) / (1.0 - k)).round() as u8,
            k: (100.0 * k).round() as u8,
            a: self.a,
        }
    }

    /// Converts to [`Gray`] using ITU-R BT.601 luminance.
    #[must_use]
    pub fn to_gray(self) -> Gray {
        let luminance =
            f64::from(self.r) * 0.299 + f64::from(self.g) * 0.587 + f64::from(self.b) * 0.114;
        Gray {
            value: ((luminance / 255.0) * 100.0).round() as u8,
            a: self.a,
        }
    }
}

impl FromStr for Rgb {
    type Err = QrCodeError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::parse(value)
    }
}

fn parse_channel(raw: &str, channel: &'static str, max: u8) -> Result<u8, QrCodeError> {
    let val: i32 = raw
        .parse()
        .map_err(|_| QrCodeError::InvalidColorFormat(raw.to_owned()))?;
    if val < 0 || val > i32::from(max) {
        return Err(QrCodeError::InvalidColorChannel {
            channel,
            min: 0,
            max,
            value: val,
        });
    }
    Ok(val as u8)
}
