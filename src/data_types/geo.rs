use std::fmt;

use crate::data_types::DataType;
use crate::data_types::uri_encoding::encode_query_params;
use crate::error::QrCodeError;

/// Geographic coordinate QR payload (`geo:<lat>,<lng>[?name=<label>]`).
#[derive(Debug, Clone, PartialEq)]
pub struct Geo {
    latitude: f64,
    longitude: f64,
    name: Option<String>,
}

impl Geo {
    /// Creates a new geographic location payload.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if `latitude` is outside `-90..=90` or
    /// `longitude` is outside `-180..=180` (or non-finite).
    pub fn new(latitude: f64, longitude: f64) -> Result<Self, QrCodeError> {
        if !latitude.is_finite() || !(-90.0..=90.0).contains(&latitude) {
            return Err(QrCodeError::InvalidDataTypeArgument {
                data_type: "Geo",
                message: format!("latitude must be between -90 and 90, got {latitude}"),
            });
        }
        if !longitude.is_finite() || !(-180.0..=180.0).contains(&longitude) {
            return Err(QrCodeError::InvalidDataTypeArgument {
                data_type: "Geo",
                message: format!("longitude must be between -180 and 180, got {longitude}"),
            });
        }

        Ok(Self {
            latitude,
            longitude,
            name: None,
        })
    }

    /// Sets an optional location label.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

impl DataType for Geo {
    fn payload(&self) -> Result<String, QrCodeError> {
        let base = format!(
            "geo:{},{}",
            format_coord(self.latitude),
            format_coord(self.longitude)
        );
        match &self.name {
            Some(name) => Ok(format!("{base}?{}", encode_query_params(&[("name", name)]))),
            None => Ok(base),
        }
    }
}

impl fmt::Display for Geo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.payload() {
            Ok(p) => f.write_str(&p),
            Err(_) => Err(fmt::Error),
        }
    }
}

fn format_coord(value: f64) -> String {
    if value.abs() < 1e-10 {
        return "0".to_owned();
    }
    value.to_string()
}
