use std::fmt;

use crate::data_types::DataType;
use crate::error::QrCodeError;

/// MeCard contact QR payload (`MECARD:N:<name>;...;;`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeCard {
    name: String,
    phone: Option<String>,
    email: Option<String>,
    url: Option<String>,
    address: Option<String>,
    reading: Option<String>,
    nickname: Option<String>,
    phone2: Option<String>,
    phone3: Option<String>,
    video_phone: Option<String>,
    note: Option<String>,
    birthday: Option<String>,
    post_office_box: Option<String>,
}

impl MeCard {
    /// Creates a new `MeCard` payload with the required contact name.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if `name` is empty.
    pub fn new(name: impl Into<String>) -> Result<Self, QrCodeError> {
        let name = name.into();
        if name.is_empty() {
            return Err(QrCodeError::InvalidDataTypeArgument {
                data_type: "MeCard",
                message: "MeCard name must be a non-empty string".to_owned(),
            });
        }
        Ok(Self {
            name,
            phone: None,
            email: None,
            url: None,
            address: None,
            reading: None,
            nickname: None,
            phone2: None,
            phone3: None,
            video_phone: None,
            note: None,
            birthday: None,
            post_office_box: None,
        })
    }

    /// Sets primary telephone (`TEL:`).
    #[must_use]
    pub fn phone(mut self, phone: impl Into<String>) -> Self {
        self.phone = Some(phone.into());
        self
    }
    /// Sets email address (`EMAIL:`).
    #[must_use]
    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = Some(email.into());
        self
    }
    /// Sets website URL (`URL:`).
    #[must_use]
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }
    /// Sets street address (`ADR:`).
    #[must_use]
    pub fn address(mut self, address: impl Into<String>) -> Self {
        self.address = Some(address.into());
        self
    }
    /// Sets phonetic name reading (`SOUND:`).
    #[must_use]
    pub fn reading(mut self, reading: impl Into<String>) -> Self {
        self.reading = Some(reading.into());
        self
    }
    /// Sets nickname (`NICKNAME:`).
    #[must_use]
    pub fn nickname(mut self, nickname: impl Into<String>) -> Self {
        self.nickname = Some(nickname.into());
        self
    }
    /// Sets secondary telephone (`TEL:`).
    #[must_use]
    pub fn phone2(mut self, phone2: impl Into<String>) -> Self {
        self.phone2 = Some(phone2.into());
        self
    }
    /// Sets tertiary telephone (`TEL:`).
    #[must_use]
    pub fn phone3(mut self, phone3: impl Into<String>) -> Self {
        self.phone3 = Some(phone3.into());
        self
    }
    /// Sets videophone number (`TEL-AV:`).
    #[must_use]
    pub fn video_phone(mut self, video_phone: impl Into<String>) -> Self {
        self.video_phone = Some(video_phone.into());
        self
    }
    /// Sets memo note (`NOTE:`).
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }
    /// Sets birthday (`BDAY:`).
    #[must_use]
    pub fn birthday(mut self, birthday: impl Into<String>) -> Self {
        self.birthday = Some(birthday.into());
        self
    }
    /// Sets post office box (`POBOX:`).
    #[must_use]
    pub fn post_office_box(mut self, pobox: impl Into<String>) -> Self {
        self.post_office_box = Some(pobox.into());
        self
    }
}

impl DataType for MeCard {
    fn payload(&self) -> Result<String, QrCodeError> {
        let mut out = format!("MECARD:N:{};", escape_mecard_name(&self.name));
        push_field(
            &mut out,
            "SOUND",
            self.reading.as_deref(),
            escape_mecard_value,
        );
        push_field(
            &mut out,
            "NICKNAME",
            self.nickname.as_deref(),
            escape_mecard_value,
        );
        push_field(&mut out, "TEL", self.phone.as_deref(), escape_mecard_value);
        push_field(&mut out, "TEL", self.phone2.as_deref(), escape_mecard_value);
        push_field(&mut out, "TEL", self.phone3.as_deref(), escape_mecard_value);
        push_field(
            &mut out,
            "TEL-AV",
            self.video_phone.as_deref(),
            escape_mecard_value,
        );
        push_field(
            &mut out,
            "EMAIL",
            self.email.as_deref(),
            escape_mecard_value,
        );
        push_field(&mut out, "NOTE", self.note.as_deref(), escape_mecard_value);
        push_field(
            &mut out,
            "BDAY",
            self.birthday.as_deref(),
            escape_mecard_value,
        );
        push_field(
            &mut out,
            "ADR",
            self.address.as_deref(),
            escape_mecard_value,
        );
        push_field(
            &mut out,
            "POBOX",
            self.post_office_box.as_deref(),
            escape_mecard_value,
        );
        push_field(&mut out, "URL", self.url.as_deref(), escape_mecard_url);
        out.push(';');
        Ok(out)
    }
}

impl fmt::Display for MeCard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.payload() {
            Ok(p) => f.write_str(&p),
            Err(_) => Err(fmt::Error),
        }
    }
}

fn push_field(out: &mut String, tag: &str, value: Option<&str>, escaper: fn(&str) -> String) {
    if let Some(val) = value.filter(|v| !v.is_empty()) {
        out.push_str(&format!("{tag}:{};", escaper(val)));
    }
}

fn escape_mecard_name(value: &str) -> String {
    escape_chars(value, &['\\', ';', ':'])
}

fn escape_mecard_value(value: &str) -> String {
    escape_chars(value, &['\\', ';', ':', ','])
}

fn escape_mecard_url(value: &str) -> String {
    escape_chars(value, &['\\', ';'])
}

fn escape_chars(value: &str, targets: &[char]) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        if targets.contains(&ch) {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}
