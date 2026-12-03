use std::fmt;

use crate::data_types::DataType;
use crate::data_types::phone_validation::validate_phone_number;
use crate::data_types::uri_encoding::encode_query_params;
use crate::error::QrCodeError;

/// WhatsApp click-to-chat QR payload (`https://wa.me/<number>[?text=<message>]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhatsApp {
    phone_number: String,
    message: Option<String>,
}

impl WhatsApp {
    /// Creates a new `WhatsApp` payload.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if the phone number is empty or invalid.
    pub fn new(phone_number: impl Into<String>) -> Result<Self, QrCodeError> {
        let raw = phone_number.into();
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(QrCodeError::InvalidDataTypeArgument {
                data_type: "WhatsApp",
                message: "WhatsApp phone number cannot be empty".to_owned(),
            });
        }
        let cleaned = validate_phone_number(trimmed, "WhatsApp")?;
        let stripped = cleaned.trim_start_matches('+').to_owned();
        Ok(Self {
            phone_number: stripped,
            message: None,
        })
    }

    /// Attaches a pre-filled WhatsApp message text.
    #[must_use]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }
}

impl DataType for WhatsApp {
    fn payload(&self) -> Result<String, QrCodeError> {
        let uri = format!("https://wa.me/{}", self.phone_number);
        match self.message.as_deref().filter(|m| !m.is_empty()) {
            Some(msg) => Ok(format!("{uri}?{}", encode_query_params(&[("text", msg)]))),
            None => Ok(uri),
        }
    }
}

impl fmt::Display for WhatsApp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.payload() {
            Ok(p) => f.write_str(&p),
            Err(_) => Err(fmt::Error),
        }
    }
}
