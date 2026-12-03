use std::fmt;

use crate::data_types::DataType;
use crate::error::QrCodeError;

/// Wi-Fi network credentials QR payload (`WIFI:S:<ssid>;T:<enc>;[P:<pass>;][H:true;];`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WiFi {
    ssid: String,
    encryption: Option<String>,
    password: Option<String>,
    hidden: bool,
}

impl WiFi {
    /// Creates a new Wi-Fi payload with the given network SSID.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if `ssid` is empty.
    pub fn new(ssid: impl Into<String>) -> Result<Self, QrCodeError> {
        let ssid = ssid.into();
        if ssid.is_empty() {
            return Err(QrCodeError::InvalidDataTypeArgument {
                data_type: "WiFi",
                message: "WiFi SSID must be a non-empty string".to_owned(),
            });
        }
        Ok(Self {
            ssid,
            encryption: None,
            password: None,
            hidden: false,
        })
    }

    /// Sets the encryption type (`WEP`, `WPA`, `WPA2`, `WPA3`, or `NOPASS`).
    ///
    /// `WPA2` and `WPA3` normalize to `WPA` per the Wi-Fi QR specification.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if the encryption type is unsupported or
    /// `NOPASS` is combined with a non-empty password.
    pub fn encryption(mut self, encryption: impl Into<String>) -> Result<Self, QrCodeError> {
        let raw = encryption.into();
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            self.encryption = None;
            return Ok(self);
        }
        let normalized = normalize_encryption(trimmed)?;
        if normalized == "NOPASS" && self.has_password() {
            return Err(QrCodeError::InvalidDataTypeArgument {
                data_type: "WiFi",
                message: "WiFi password cannot be provided when encryption is NOPASS".to_owned(),
            });
        }
        self.encryption = Some(normalized);
        Ok(self)
    }

    /// Sets the network password.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if encryption was explicitly set to `NOPASS`
    /// and a non-empty password is provided.
    pub fn password(mut self, password: impl Into<String>) -> Result<Self, QrCodeError> {
        let pass = password.into();
        if self.encryption.as_deref() == Some("NOPASS") && !pass.is_empty() {
            return Err(QrCodeError::InvalidDataTypeArgument {
                data_type: "WiFi",
                message: "WiFi password cannot be provided when encryption is NOPASS".to_owned(),
            });
        }
        self.password = if pass.is_empty() { None } else { Some(pass) };
        Ok(self)
    }

    /// Marks the SSID as hidden (`H:true;`).
    #[must_use]
    pub const fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }

    fn has_password(&self) -> bool {
        self.password.as_deref().is_some_and(|p| !p.is_empty())
    }
}

impl DataType for WiFi {
    fn payload(&self) -> Result<String, QrCodeError> {
        let enc = match &self.encryption {
            Some(e) => e.as_str(),
            None if self.has_password() => "WPA",
            None => "NOPASS",
        };

        let mut out = format!("WIFI:S:{};T:{enc};", escape_wifi(&self.ssid));
        if let Some(pass) = self.password.as_deref().filter(|p| !p.is_empty()) {
            out.push_str(&format!("P:{};", escape_wifi(pass)));
        }
        if self.hidden {
            out.push_str("H:true;");
        }
        out.push(';');
        Ok(out)
    }
}

impl fmt::Display for WiFi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.payload() {
            Ok(p) => f.write_str(&p),
            Err(_) => Err(fmt::Error),
        }
    }
}

fn normalize_encryption(raw: &str) -> Result<String, QrCodeError> {
    let upper = raw.to_ascii_uppercase();
    match upper.as_str() {
        "WPA2" | "WPA3" | "WPA" => Ok("WPA".to_owned()),
        "WEP" => Ok("WEP".to_owned()),
        "NOPASS" => Ok("NOPASS".to_owned()),
        _ => Err(QrCodeError::InvalidDataTypeArgument {
            data_type: "WiFi",
            message: format!(
                "WiFi encryption must be WEP, WPA, WPA2, WPA3 or NOPASS. Got: {upper}"
            ),
        }),
    }
}

fn escape_wifi(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' | ';' | ':' | ',' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}
