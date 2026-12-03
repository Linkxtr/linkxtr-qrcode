use std::fmt;

use sha2::{Digest, Sha256};

use crate::data_types::DataType;
use crate::data_types::calendar_timestamp::CalendarTimestamp;
use crate::error::QrCodeError;

/// iCalendar (`VCALENDAR`/`VEVENT`) QR payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarEvent {
    summary: String,
    start: CalendarTimestamp,
    end: CalendarTimestamp,
    description: Option<String>,
    location: Option<String>,
    custom_uid: Option<String>,
}

impl CalendarEvent {
    /// Creates a new `CalendarEvent`, validating non-empty `summary` and `end > start`.
    ///
    /// `start` and `end` accept [`CalendarTimestamp`], `i64` Unix timestamps,
    /// `std::time::SystemTime`, or ISO-8601 date-time strings (`&str` / `String`).
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if `summary` is empty, dates fail to
    /// parse, or `end <= start`.
    pub fn new<S, E>(summary: impl Into<String>, start: S, end: E) -> Result<Self, QrCodeError>
    where
        S: TryInto<CalendarTimestamp>,
        S::Error: Into<QrCodeError>,
        E: TryInto<CalendarTimestamp>,
        E::Error: Into<QrCodeError>,
    {
        let summary = summary.into();
        if summary.is_empty() {
            return Err(QrCodeError::InvalidDataTypeArgument {
                data_type: "CalendarEvent",
                message: "the summary must be a non-empty string".to_owned(),
            });
        }

        let start_ts = start.try_into().map_err(Into::into)?;
        let end_ts = end.try_into().map_err(Into::into)?;
        if end_ts <= start_ts {
            return Err(QrCodeError::InvalidDataTypeArgument {
                data_type: "CalendarEvent",
                message: "the end date must be after the start date".to_owned(),
            });
        }

        Ok(Self {
            summary,
            start: start_ts,
            end: end_ts,
            description: None,
            location: None,
            custom_uid: None,
        })
    }

    /// Sets the event description.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the event location.
    #[must_use]
    pub fn location(mut self, location: impl Into<String>) -> Self {
        self.location = Some(location.into());
        self
    }

    /// Sets a custom event UID (CRLF characters are stripped to prevent iCalendar injection).
    #[must_use]
    pub fn uid(mut self, uid: impl Into<String>) -> Self {
        self.custom_uid = Some(uid.into());
        self
    }

    /// Returns the resolved UID (either sanitized custom UID or deterministic content hash).
    #[must_use]
    pub fn resolved_uid(&self) -> String {
        if let Some(uid) = &self.custom_uid {
            let sanitized: String = uid.chars().filter(|c| *c != '\r' && *c != '\n').collect();
            if !sanitized.is_empty() {
                return sanitized;
            }
        }

        let mut hasher = Sha256::new();
        hasher.update(self.summary.as_bytes());
        hasher.update(self.start.as_unix().to_string().as_bytes());
        hasher.update(self.end.as_unix().to_string().as_bytes());
        if let Some(desc) = &self.description {
            hasher.update(desc.as_bytes());
        }
        if let Some(loc) = &self.location {
            hasher.update(loc.as_bytes());
        }
        let digest = hex::encode(hasher.finalize());
        format!("{}@linkxtr-qrcode", &digest[..40])
    }

    /// Renders the iCalendar payload using an explicit `DTSTAMP` (useful for deterministic tests).
    ///
    /// # Errors
    ///
    /// Never fails once constructed via [`CalendarEvent::new`].
    pub fn payload_with_dtstamp(&self, dtstamp: CalendarTimestamp) -> String {
        let mut lines = vec![
            "BEGIN:VCALENDAR".to_owned(),
            "VERSION:2.0".to_owned(),
            "PRODID:-//Linkxtr//LaravelQrCode//EN".to_owned(),
            "BEGIN:VEVENT".to_owned(),
            format!("UID:{}", self.resolved_uid()),
            format!("DTSTAMP:{}", dtstamp.to_ical_utc()),
            format!("SUMMARY:{}", escape_ical(&self.summary)),
        ];

        if let Some(desc) = self.description.as_deref().filter(|s| !s.is_empty()) {
            lines.push(format!("DESCRIPTION:{}", escape_ical(desc)));
        }
        if let Some(loc) = self.location.as_deref().filter(|s| !s.is_empty()) {
            lines.push(format!("LOCATION:{}", escape_ical(loc)));
        }

        lines.push(format!("DTSTART:{}", self.start.to_ical_utc()));
        lines.push(format!("DTEND:{}", self.end.to_ical_utc()));
        lines.push("END:VEVENT".to_owned());
        lines.push("END:VCALENDAR".to_owned());
        lines.push(String::new());
        lines.join("\r\n")
    }
}

impl DataType for CalendarEvent {
    fn payload(&self) -> Result<String, QrCodeError> {
        Ok(self.payload_with_dtstamp(CalendarTimestamp::now()))
    }
}

impl fmt::Display for CalendarEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.payload() {
            Ok(p) => f.write_str(&p),
            Err(_) => Err(fmt::Error),
        }
    }
}

fn escape_ical(value: &str) -> String {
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
