use std::fmt;

use crate::data_types::DataType;
use crate::data_types::phone_validation::validate_phone_number;
use crate::data_types::uri_encoding::encode_query_params;
use crate::error::QrCodeError;

/// `sms:` message QR payload (`sms:<phone>[?body=<message>]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sms {
    phone_number: String,
    message: Option<String>,
}

impl Sms {
    /// Creates a new `Sms` payload.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if the phone number is invalid.
    pub fn new(phone_number: impl Into<String>) -> Result<Self, QrCodeError> {
        let raw = phone_number.into();
        let cleaned = validate_phone_number(&raw, "SMS")?;
        Ok(Self {
            phone_number: cleaned,
            message: None,
        })
    }

    /// Attaches a pre-filled SMS message body.
    #[must_use]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }
}

impl DataType for Sms {
    fn payload(&self) -> Result<String, QrCodeError> {
        let uri = format!("sms:{}", self.phone_number);
        match self.message.as_deref().filter(|m| !m.is_empty()) {
            Some(msg) => Ok(format!("{uri}?{}", encode_query_params(&[("body", msg)]))),
            None => Ok(uri),
        }
    }
}

impl fmt::Display for Sms {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.payload() {
            Ok(p) => f.write_str(&p),
            Err(_) => Err(fmt::Error),
        }
    }
}
