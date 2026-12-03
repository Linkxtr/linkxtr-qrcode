//! Structured QR code payload builders for 12 standard data formats.

mod btc;
mod calendar_event;
mod calendar_timestamp;
mod email;
mod ethereum;
mod geo;
mod mecard;
mod phone_number;
mod phone_validation;
mod sms;
mod telegram;
mod uri_encoding;
mod vcard;
mod whatsapp;
mod wifi;

pub use btc::{Btc, BtcAmount};
pub use calendar_event::CalendarEvent;
pub use calendar_timestamp::CalendarTimestamp;
pub use email::Email;
pub use ethereum::{EthAmount, Ethereum};
pub use geo::Geo;
pub use mecard::MeCard;
pub use phone_number::PhoneNumber;
pub use sms::Sms;
pub use telegram::Telegram;
pub use vcard::VCard;
pub use whatsapp::WhatsApp;
pub use wifi::WiFi;

use crate::error::QrCodeError;

/// Trait implemented by all structured QR payload types.
pub trait DataType {
    /// Encodes this data type into its canonical QR payload string.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::InvalidDataTypeArgument`] if validation fails.
    fn payload(&self) -> Result<String, QrCodeError>;
}
