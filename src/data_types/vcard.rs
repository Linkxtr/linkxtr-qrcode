use std::fmt;

use crate::data_types::DataType;
use crate::error::QrCodeError;

/// vCard 3.0 contact QR payload (`BEGIN:VCARD\r\nVERSION:3.0\r\n...`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VCard {
    name: String,
    phone: Option<String>,
    email: Option<String>,
    company: Option<String>,
    job: Option<String>,
    first_name: Option<String>,
    last_name: Option<String>,
    email_work: Option<String>,
    email_home: Option<String>,
    phone_work: Option<String>,
    phone_home: Option<String>,
    phone_cell: Option<String>,
    role: Option<String>,
    address: Option<String>,
    url: Option<String>,
    note: Option<String>,
    birthday: Option<String>,
}

impl VCard {
    /// Creates a new `VCard` payload with the required formatted name (`FN:`).
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if `name` is empty.
    pub fn new(name: impl Into<String>) -> Result<Self, QrCodeError> {
        let name = name.into();
        if name.is_empty() {
            return Err(QrCodeError::InvalidDataTypeArgument {
                data_type: "VCard",
                message: "VCard name must be a non-empty string".to_owned(),
            });
        }
        Ok(Self {
            name,
            phone: None,
            email: None,
            company: None,
            job: None,
            first_name: None,
            last_name: None,
            email_work: None,
            email_home: None,
            phone_work: None,
            phone_home: None,
            phone_cell: None,
            role: None,
            address: None,
            url: None,
            note: None,
            birthday: None,
        })
    }

    /// Sets general telephone (`TEL:`).
    #[must_use]
    pub fn phone(mut self, v: impl Into<String>) -> Self {
        self.phone = Some(v.into());
        self
    }
    /// Sets general email (`EMAIL;type=INTERNET:`).
    #[must_use]
    pub fn email(mut self, v: impl Into<String>) -> Self {
        self.email = Some(v.into());
        self
    }
    /// Sets organization (`ORG:`).
    #[must_use]
    pub fn company(mut self, v: impl Into<String>) -> Self {
        self.company = Some(v.into());
        self
    }
    /// Sets job title (`TITLE:`).
    #[must_use]
    pub fn job(mut self, v: impl Into<String>) -> Self {
        self.job = Some(v.into());
        self
    }
    /// Sets given first name (`N:`).
    #[must_use]
    pub fn first_name(mut self, v: impl Into<String>) -> Self {
        self.first_name = Some(v.into());
        self
    }
    /// Sets family last name (`N:`).
    #[must_use]
    pub fn last_name(mut self, v: impl Into<String>) -> Self {
        self.last_name = Some(v.into());
        self
    }
    /// Sets work email (`EMAIL;type=INTERNET,WORK:`).
    #[must_use]
    pub fn email_work(mut self, v: impl Into<String>) -> Self {
        self.email_work = Some(v.into());
        self
    }
    /// Sets home email (`EMAIL;type=INTERNET,HOME:`).
    #[must_use]
    pub fn email_home(mut self, v: impl Into<String>) -> Self {
        self.email_home = Some(v.into());
        self
    }
    /// Sets work telephone (`TEL;type=WORK:`).
    #[must_use]
    pub fn phone_work(mut self, v: impl Into<String>) -> Self {
        self.phone_work = Some(v.into());
        self
    }
    /// Sets home telephone (`TEL;type=HOME:`).
    #[must_use]
    pub fn phone_home(mut self, v: impl Into<String>) -> Self {
        self.phone_home = Some(v.into());
        self
    }
    /// Sets mobile telephone (`TEL;type=CELL:`).
    #[must_use]
    pub fn phone_cell(mut self, v: impl Into<String>) -> Self {
        self.phone_cell = Some(v.into());
        self
    }
    /// Sets role (`ROLE:`).
    #[must_use]
    pub fn role(mut self, v: impl Into<String>) -> Self {
        self.role = Some(v.into());
        self
    }
    /// Sets street address (`ADR:;;<addr>;;;;`).
    #[must_use]
    pub fn address(mut self, v: impl Into<String>) -> Self {
        self.address = Some(v.into());
        self
    }
    /// Sets website URL (`URL:`).
    #[must_use]
    pub fn url(mut self, v: impl Into<String>) -> Self {
        self.url = Some(v.into());
        self
    }
    /// Sets note (`NOTE:`).
    #[must_use]
    pub fn note(mut self, v: impl Into<String>) -> Self {
        self.note = Some(v.into());
        self
    }
    /// Sets birthday (`BDAY:`).
    #[must_use]
    pub fn birthday(mut self, v: impl Into<String>) -> Self {
        self.birthday = Some(v.into());
        self
    }
}

impl DataType for VCard {
    fn payload(&self) -> Result<String, QrCodeError> {
        let mut lines = vec![
            "BEGIN:VCARD".to_owned(),
            "VERSION:3.0".to_owned(),
            format!("FN:{}", escape_vcard(&self.name)),
        ];

        if self.first_name.is_some() || self.last_name.is_some() {
            let last = self.last_name.as_deref().unwrap_or("");
            let first = self.first_name.as_deref().unwrap_or("");
            lines.push(format!(
                "N:{};{};;;",
                escape_vcard(last),
                escape_vcard(first)
            ));
        }

        push_line(&mut lines, "ORG", self.company.as_deref());
        push_line(&mut lines, "TITLE", self.job.as_deref());
        push_line(&mut lines, "ROLE", self.role.as_deref());
        push_line(&mut lines, "EMAIL;type=INTERNET", self.email.as_deref());
        push_line(
            &mut lines,
            "EMAIL;type=INTERNET,WORK",
            self.email_work.as_deref(),
        );
        push_line(
            &mut lines,
            "EMAIL;type=INTERNET,HOME",
            self.email_home.as_deref(),
        );
        push_line(&mut lines, "TEL", self.phone.as_deref());
        push_line(&mut lines, "TEL;type=WORK", self.phone_work.as_deref());
        push_line(&mut lines, "TEL;type=HOME", self.phone_home.as_deref());
        push_line(&mut lines, "TEL;type=CELL", self.phone_cell.as_deref());

        if let Some(addr) = self.address.as_deref().filter(|s| !s.is_empty()) {
            lines.push(format!("ADR:;;{};;;;", escape_vcard(addr)));
        }

        push_line(&mut lines, "URL", self.url.as_deref());
        push_line(&mut lines, "NOTE", self.note.as_deref());
        push_line(&mut lines, "BDAY", self.birthday.as_deref());
        lines.push("END:VCARD".to_owned());
        lines.push(String::new());

        Ok(lines.join("\r\n"))
    }
}

impl fmt::Display for VCard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.payload() {
            Ok(p) => f.write_str(&p),
            Err(_) => Err(fmt::Error),
        }
    }
}

fn push_line(lines: &mut Vec<String>, prefix: &str, value: Option<&str>) {
    if let Some(val) = value.filter(|v| !v.is_empty()) {
        lines.push(format!("{prefix}:{}", escape_vcard(val)));
    }
}

fn escape_vcard(value: &str) -> String {
    let normalized = value.replace("\r\n", "\n").replace('\r', "\n");
    let mut out = String::with_capacity(normalized.len());
    for ch in normalized.chars() {
        match ch {
            '\\' | ';' | ',' => {
                out.push('\\');
                out.push(ch);
            }
            '\n' => out.push_str("\\n"),
            _ => out.push(ch),
        }
    }
    out
}
