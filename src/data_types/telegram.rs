use std::fmt;

use crate::data_types::DataType;
use crate::error::QrCodeError;

/// Telegram profile link QR payload (`https://t.me/<username>`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Telegram {
    username: String,
}

impl Telegram {
    /// Creates a new `Telegram` payload, trimming whitespace and any leading `@`.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if the username does not match
    /// `^[a-zA-Z][a-zA-Z0-9_]{4,31}$`.
    pub fn new(username: impl Into<String>) -> Result<Self, QrCodeError> {
        let raw = username.into();
        let cleaned = raw.trim().trim_start_matches('@');
        if !is_valid_telegram_username(cleaned) {
            return Err(QrCodeError::InvalidDataTypeArgument {
                data_type: "Telegram",
                message: format!("invalid Telegram username format: `{raw}`"),
            });
        }
        Ok(Self {
            username: cleaned.to_owned(),
        })
    }
}

impl DataType for Telegram {
    fn payload(&self) -> Result<String, QrCodeError> {
        Ok(format!("https://t.me/{}", self.username))
    }
}

impl fmt::Display for Telegram {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.payload() {
            Ok(p) => f.write_str(&p),
            Err(_) => Err(fmt::Error),
        }
    }
}

fn is_valid_telegram_username(s: &str) -> bool {
    let len = s.len();
    if !(5..=32).contains(&len) {
        return false;
    }
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_alphabetic() && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}
