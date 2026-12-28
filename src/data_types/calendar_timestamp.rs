use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::QrCodeError;

/// UTC timestamp in whole seconds used by [`CalendarEvent`](super::CalendarEvent).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarTimestamp {
    unix_seconds: i64,
}

impl CalendarTimestamp {
    /// Creates a timestamp from Unix epoch seconds.
    #[must_use]
    pub const fn from_unix(unix_seconds: i64) -> Self {
        Self { unix_seconds }
    }

    /// Returns the current system clock timestamp in UTC seconds.
    #[must_use]
    pub fn now() -> Self {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        Self { unix_seconds: secs }
    }

    /// Returns Unix epoch seconds.
    #[must_use]
    pub const fn as_unix(self) -> i64 {
        self.unix_seconds
    }

    /// Formats as iCalendar UTC string `YYYYMMDDTHHMMSSZ`.
    #[must_use]
    pub fn to_ical_utc(self) -> String {
        let days = self.unix_seconds.div_euclid(86_400);
        let secs = self.unix_seconds.rem_euclid(86_400);
        let (year, month, day) = civil_from_days(days);
        let hour = secs / 3_600;
        let minute = (secs % 3_600) / 60;
        let second = secs % 60;
        format!("{year:04}{month:02}{day:02}T{hour:02}{minute:02}{second:02}Z")
    }

    /// Parses ISO-8601 / RFC 3339 date-time strings (`YYYY-MM-DD`, `YYYY-MM-DD HH:MM:SS[+HH:MM|Z]`, `YYYYMMDDTHHMMSSZ`).
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if the string is not a valid date/time.
    pub fn parse(input: &str) -> Result<Self, QrCodeError> {
        let s = input.trim();
        if s.len() == 16 && s.as_bytes()[8] == b'T' && s.ends_with('Z') {
            return parse_compact_ical(s);
        }

        parse_iso_datetime(s).ok_or_else(|| QrCodeError::InvalidDataTypeArgument {
            data_type: "CalendarEvent",
            message: format!("invalid date/time `{input}`"),
        })
    }
}

impl From<i64> for CalendarTimestamp {
    fn from(unix_seconds: i64) -> Self {
        Self { unix_seconds }
    }
}

impl From<SystemTime> for CalendarTimestamp {
    fn from(time: SystemTime) -> Self {
        match time.duration_since(UNIX_EPOCH) {
            Ok(d) => Self {
                unix_seconds: d.as_secs() as i64,
            },
            Err(e) => Self {
                unix_seconds: -(e.duration().as_secs() as i64),
            },
        }
    }
}

impl FromStr for CalendarTimestamp {
    type Err = QrCodeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl TryFrom<&str> for CalendarTimestamp {
    type Error = QrCodeError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl TryFrom<String> for CalendarTimestamp {
    type Error = QrCodeError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

fn parse_compact_ical(s: &str) -> Result<CalendarTimestamp, QrCodeError> {
    let err = || QrCodeError::InvalidDataTypeArgument {
        data_type: "CalendarEvent",
        message: format!("invalid date/time `{s}`"),
    };
    let y: i64 = s[0..4].parse().map_err(|_| err())?;
    let m: u32 = s[4..6].parse().map_err(|_| err())?;
    let d: u32 = s[6..8].parse().map_err(|_| err())?;
    let hh: i64 = s[9..11].parse().map_err(|_| err())?;
    let mm: i64 = s[11..13].parse().map_err(|_| err())?;
    let ss: i64 = s[13..15].parse().map_err(|_| err())?;
    build_timestamp(y, m, d, hh, mm, ss, 0).ok_or_else(err)
}

fn parse_iso_datetime(s: &str) -> Option<CalendarTimestamp> {
    if s.len() < 10 {
        return None;
    }
    let bytes = s.as_bytes();
    if bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let y: i64 = s[0..4].parse().ok()?;
    let m: u32 = s[5..7].parse().ok()?;
    let d: u32 = s[8..10].parse().ok()?;

    if s.len() == 10 {
        return build_timestamp(y, m, d, 0, 0, 0, 0);
    }

    let sep = bytes[10];
    if sep != b'T' && sep != b't' && sep != b' ' {
        return None;
    }

    let rest = &s[11..];
    let (time_part, offset_secs) = split_timezone(rest)?;
    let (hh, mm, ss) = parse_hms(time_part)?;
    build_timestamp(y, m, d, hh, mm, ss, offset_secs)
}

fn split_timezone(rest: &str) -> Option<(&str, i64)> {
    if let Some(t) = rest.strip_suffix('Z').or_else(|| rest.strip_suffix('z')) {
        return Some((t, 0));
    }
    if let Some(pos) = rest.rfind(['+', '-']) {
        let (t, off) = rest.split_at(pos);
        let sign = if off.starts_with('+') { 1_i64 } else { -1_i64 };
        let digits = &off[1..];
        let (oh, om) = digits.split_once(':')?;
        let oh: i64 = oh.parse().ok()?;
        let om: i64 = om.parse().ok()?;
        if oh > 23 || om > 59 {
            return None;
        }
        return Some((t, sign * (oh * 3_600 + om * 60)));
    }
    Some((rest, 0))
}

fn parse_hms(time: &str) -> Option<(i64, i64, i64)> {
    let mut parts = time.split(':');
    let hh: i64 = parts.next()?.parse().ok()?;
    let mm: i64 = parts.next()?.parse().ok()?;
    let ss_raw = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    let ss_int = ss_raw.split('.').next()?;
    let ss: i64 = ss_int.parse().ok()?;
    Some((hh, mm, ss))
}

fn build_timestamp(
    year: i64,
    month: u32,
    day: u32,
    hour: i64,
    minute: i64,
    second: i64,
    offset_secs: i64,
) -> Option<CalendarTimestamp> {
    if !(1..=12).contains(&month)
        || !(0..=23).contains(&hour)
        || !(0..=59).contains(&minute)
        || !(0..=59).contains(&second)
    {
        return None;
    }
    if day < 1 || day > days_in_month(year, month) {
        return None;
    }
    let days = days_from_civil(year, month as i64, i64::from(day));
    let utc = days * 86_400 + hour * 3_600 + minute * 60 + second - offset_secs;
    Some(CalendarTimestamp { unix_seconds: utc })
}

const fn days_in_month(year: i64, month: u32) -> u32 {
    let leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    }
}

/// Howard Hinnant's civil-to-days algorithm (days since 1970-01-01).
const fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = y - if m <= 2 { 1 } else { 0 };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Howard Hinnant's days-to-civil algorithm.
const fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let y = y + if m <= 2 { 1 } else { 0 };
    (y, m as u32, d as u32)
}
