use std::fmt;

use crate::data_types::DataType;
use crate::data_types::phone_validation::validate_phone_number;
use crate::error::QrCodeError;

/// `tel:` telephone number QR payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhoneNumber {
    phone_number: String,
}

impl PhoneNumber {
    /// Creates a new `PhoneNumber` payload after normalizing and validating digits.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if the phone number format or length is invalid.
    pub fn new(phone_number: impl Into<String>) -> Result<Self, QrCodeError> {
        let raw = phone_number.into();
        let cleaned = validate_phone_number(&raw, "PhoneNumber")?;
        Ok(Self {
            phone_number: cleaned,
        })
    }
}

impl DataType for PhoneNumber {
    fn payload(&self) -> Result<String, QrCodeError> {
        Ok(format!("tel:{}", self.phone_number))
    }
}

impl fmt::Display for PhoneNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.payload() {
            Ok(p) => f.write_str(&p),
            Err(_) => Err(fmt::Error),
        }
    }
}
