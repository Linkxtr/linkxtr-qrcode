use std::fmt;

use crate::data_types::DataType;
use crate::data_types::uri_encoding::encode_query_params;
use crate::error::QrCodeError;

/// Amount input accepted by [`Ethereum`].
#[derive(Debug, Clone)]
pub enum EthAmount {
    /// Plain decimal string (e.g. `"0.000000000000000001"`).
    Decimal(String),
    /// Floating-point amount.
    Float(f64),
    /// Integer amount.
    Integer(i64),
}

impl From<&str> for EthAmount {
    fn from(value: &str) -> Self {
        Self::Decimal(value.to_owned())
    }
}

impl From<String> for EthAmount {
    fn from(value: String) -> Self {
        Self::Decimal(value)
    }
}

impl From<f64> for EthAmount {
    fn from(value: f64) -> Self {
        Self::Float(value)
    }
}

impl From<i64> for EthAmount {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}

/// EIP-681 Ethereum payment QR payload (`ethereum:<address>[?amount=<amount>]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ethereum {
    address: String,
    amount: Option<String>,
}

impl Ethereum {
    /// Creates an Ethereum address payload without an amount.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if `address` is blank.
    pub fn new(address: impl Into<String>) -> Result<Self, QrCodeError> {
        let raw = address.into();
        let trimmed = raw.trim().to_owned();
        if trimmed.is_empty() {
            return Err(QrCodeError::InvalidDataTypeArgument {
                data_type: "Ethereum",
                message: "Ethereum address must be a non-empty string".to_owned(),
            });
        }

        Ok(Self {
            address: trimmed,
            amount: None,
        })
    }

    /// Creates an Ethereum payment payload with an amount.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if `address` is blank or `amount` is invalid.
    pub fn with_amount(
        address: impl Into<String>,
        amount: impl Into<EthAmount>,
    ) -> Result<Self, QrCodeError> {
        Self::new(address)?.amount(amount)
    }

    /// Sets the transaction amount.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if `amount` is negative, non-numeric, or
    /// uses scientific notation as a string.
    pub fn amount(mut self, amount: impl Into<EthAmount>) -> Result<Self, QrCodeError> {
        let normalized = normalize_eth_amount(amount.into())?;
        if !is_valid_eth_amount(&normalized) {
            return Err(QrCodeError::InvalidDataTypeArgument {
                data_type: "Ethereum",
                message: format!(
                    "Ethereum amount must be a valid, non-negative numeric string without scientific notation. Provided value: {normalized}"
                ),
            });
        }

        self.amount = Some(normalized);
        Ok(self)
    }
}

impl DataType for Ethereum {
    fn payload(&self) -> Result<String, QrCodeError> {
        match &self.amount {
            Some(amount) => Ok(format!(
                "ethereum:{}?{}",
                self.address,
                encode_query_params(&[("amount", amount)])
            )),
            None => Ok(format!("ethereum:{}", self.address)),
        }
    }
}

impl fmt::Display for Ethereum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.payload() {
            Ok(p) => f.write_str(&p),
            Err(_) => Err(fmt::Error),
        }
    }
}

fn normalize_eth_amount(amount: EthAmount) -> Result<String, QrCodeError> {
    match amount {
        EthAmount::Decimal(s) => Ok(s),
        EthAmount::Integer(i) => Ok(i.to_string()),
        EthAmount::Float(f) => {
            if !f.is_finite() {
                return Err(QrCodeError::InvalidDataTypeArgument {
                    data_type: "Ethereum",
                    message: format!("Ethereum amount must be finite, got {f}"),
                });
            }
            if f < 0.0 {
                return Ok(f.to_string());
            }
            let s = f.to_string();
            if s.contains(['e', 'E']) {
                let fixed = format!("{f:.18}");
                let trimmed = fixed.trim_end_matches('0').trim_end_matches('.');
                return Ok(if trimmed.is_empty() {
                    "0".to_owned()
                } else {
                    trimmed.to_owned()
                });
            }
            Ok(s)
        }
    }
}

fn is_valid_eth_amount(s: &str) -> bool {
    let (int_part, frac_part) = match s.split_once('.') {
        Some((a, b)) => (a, Some(b)),
        None => (s, None),
    };

    let int_ok = int_part == "0"
        || (!int_part.is_empty()
            && !int_part.starts_with('0')
            && int_part.bytes().all(|b| b.is_ascii_digit()));
    if !int_ok {
        return false;
    }

    match frac_part {
        Some(frac) => !frac.is_empty() && frac.bytes().all(|b| b.is_ascii_digit()),
        None => true,
    }
}
