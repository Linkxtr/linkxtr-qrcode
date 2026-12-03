use std::fmt;

use crate::data_types::DataType;
use crate::data_types::uri_encoding::encode_query_params;
use crate::error::QrCodeError;

/// Amount input accepted by [`Btc::new`].
#[derive(Debug, Clone)]
pub enum BtcAmount {
    /// Decimal string amount (recommended for satoshi-level precision, e.g. `"0.00000001"`).
    Decimal(String),
    /// Floating-point amount.
    Float(f64),
    /// Integer amount.
    Integer(i64),
}

impl From<&str> for BtcAmount {
    fn from(value: &str) -> Self {
        Self::Decimal(value.to_owned())
    }
}

impl From<String> for BtcAmount {
    fn from(value: String) -> Self {
        Self::Decimal(value)
    }
}

impl From<f64> for BtcAmount {
    fn from(value: f64) -> Self {
        Self::Float(value)
    }
}

impl From<i64> for BtcAmount {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}

impl From<u64> for BtcAmount {
    fn from(value: u64) -> Self {
        Self::Decimal(value.to_string())
    }
}

/// BIP-21 Bitcoin payment QR payload (`bitcoin:<address>?amount=<amount>...`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Btc {
    address: String,
    amount: String,
    label: Option<String>,
    message: Option<String>,
    return_address: Option<String>,
}

impl Btc {
    /// Creates a new Bitcoin payment payload.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if `address` is blank or `amount` is not
    /// a non-negative plain decimal number.
    pub fn new(
        address: impl Into<String>,
        amount: impl Into<BtcAmount>,
    ) -> Result<Self, QrCodeError> {
        let address_raw = address.into();
        let trimmed = address_raw.trim().to_owned();
        if trimmed.is_empty() {
            return Err(QrCodeError::InvalidDataTypeArgument {
                data_type: "BTC",
                message: "Bitcoin address must be a non-empty string".to_owned(),
            });
        }

        let amount_str = match amount.into() {
            BtcAmount::Decimal(s) => s,
            BtcAmount::Integer(i) => i.to_string(),
            BtcAmount::Float(f) => {
                if !f.is_finite() {
                    return Err(QrCodeError::InvalidDataTypeArgument {
                        data_type: "BTC",
                        message: format!("Bitcoin amount must be finite, got {f}"),
                    });
                }
                f.to_string()
            }
        };

        if !is_plain_positive_decimal(&amount_str) {
            return Err(QrCodeError::InvalidDataTypeArgument {
                data_type: "BTC",
                message: format!(
                    "Bitcoin amount must be a positive decimal string. Provided value: {amount_str}"
                ),
            });
        }

        Ok(Self {
            address: trimmed,
            amount: amount_str,
            label: None,
            message: None,
            return_address: None,
        })
    }

    /// Sets an optional payment label.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets an optional payment message.
    #[must_use]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Sets an optional BIP-21 return address (`r=` parameter).
    #[must_use]
    pub fn return_address(mut self, return_address: impl Into<String>) -> Self {
        self.return_address = Some(return_address.into());
        self
    }
}

impl DataType for Btc {
    fn payload(&self) -> Result<String, QrCodeError> {
        let mut params: Vec<(&str, &str)> = vec![("amount", &self.amount)];
        if let Some(label) = &self.label {
            params.push(("label", label));
        }
        if let Some(message) = &self.message {
            params.push(("message", message));
        }
        if let Some(return_address) = &self.return_address {
            params.push(("r", return_address));
        }

        Ok(format!(
            "bitcoin:{}?{}",
            self.address,
            encode_query_params(&params)
        ))
    }
}

impl fmt::Display for Btc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.payload() {
            Ok(p) => f.write_str(&p),
            Err(_) => Err(fmt::Error),
        }
    }
}

fn is_plain_positive_decimal(s: &str) -> bool {
    let Some((int_part, frac_part)) = (match s.split_once('.') {
        Some((a, b)) => Some((a, Some(b))),
        None => Some((s, None)),
    }) else {
        return false;
    };

    if int_part.is_empty() || !int_part.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }

    match frac_part {
        Some(frac) => !frac.is_empty() && frac.bytes().all(|b| b.is_ascii_digit()),
        None => true,
    }
}
