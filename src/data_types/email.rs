use std::fmt;

use crate::data_types::DataType;
use crate::data_types::uri_encoding::{encode_query_params, is_valid_email};
use crate::error::QrCodeError;

/// `mailto:` QR payload with optional subject, body, CC, and BCC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email {
    address: String,
    subject: Option<String>,
    body: Option<String>,
    cc: Option<String>,
    bcc: Option<String>,
}

impl Email {
    /// Creates a new `Email` payload, validating the recipient address.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if `address` is not a valid email.
    pub fn new(address: impl Into<String>) -> Result<Self, QrCodeError> {
        let addr = address.into();
        if !is_valid_email(&addr) {
            return Err(QrCodeError::InvalidDataTypeArgument {
                data_type: "Email",
                message: format!("invalid email address `{addr}`"),
            });
        }

        Ok(Self {
            address: addr,
            subject: None,
            body: None,
            cc: None,
            bcc: None,
        })
    }

    /// Sets the email subject.
    #[must_use]
    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = Some(subject.into());
        self
    }

    /// Sets the email body.
    #[must_use]
    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self
    }

    /// Sets and validates the CC email address.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if `cc` is not a valid email.
    pub fn cc(mut self, cc: impl Into<String>) -> Result<Self, QrCodeError> {
        let addr = cc.into();
        if !is_valid_email(&addr) {
            return Err(QrCodeError::InvalidDataTypeArgument {
                data_type: "Email",
                message: format!("invalid CC email address `{addr}`"),
            });
        }
        self.cc = Some(addr);
        Ok(self)
    }

    /// Sets and validates the BCC email address.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if `bcc` is not a valid email.
    pub fn bcc(mut self, bcc: impl Into<String>) -> Result<Self, QrCodeError> {
        let addr = bcc.into();
        if !is_valid_email(&addr) {
            return Err(QrCodeError::InvalidDataTypeArgument {
                data_type: "Email",
                message: format!("invalid BCC email address `{addr}`"),
            });
        }
        self.bcc = Some(addr);
        Ok(self)
    }
}

impl DataType for Email {
    fn payload(&self) -> Result<String, QrCodeError> {
        let mut params: Vec<(&str, &str)> = Vec::new();
        if let Some(subject) = self.subject.as_deref().filter(|s| !s.is_empty()) {
            params.push(("subject", subject));
        }
        if let Some(body) = self.body.as_deref().filter(|s| !s.is_empty()) {
            params.push(("body", body));
        }
        if let Some(cc) = &self.cc {
            params.push(("cc", cc));
        }
        if let Some(bcc) = &self.bcc {
            params.push(("bcc", bcc));
        }

        if params.is_empty() {
            return Ok(format!("mailto:{}", self.address));
        }

        Ok(format!(
            "mailto:{}?{}",
            self.address,
            encode_query_params(&params)
        ))
    }
}

impl fmt::Display for Email {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.payload() {
            Ok(p) => f.write_str(&p),
            Err(_) => Err(fmt::Error),
        }
    }
}
