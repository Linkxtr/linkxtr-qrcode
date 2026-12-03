use std::borrow::Borrow;

use crate::data_types::{
    Btc, CalendarEvent, DataType, Email, Ethereum, Geo, MeCard, PhoneNumber, Sms, Telegram, VCard,
    WhatsApp, WiFi,
};
use crate::error::QrCodeError;
use crate::generator::QrCode;
use crate::result::QrCodeResult;

impl QrCode {
    /// Generates a QR code for any structured [`DataType`].
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError`] if payload validation, encoding, or rendering fails.
    pub fn generate_data(&self, data: &impl DataType) -> Result<QrCodeResult, QrCodeError> {
        let payload = data.payload()?;
        self.generate(payload)
    }

    /// Generates a Wi-Fi credentials QR code.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError`] if validation or rendering fails.
    pub fn wifi(&self, data: impl Borrow<WiFi>) -> Result<QrCodeResult, QrCodeError> {
        self.generate_data(data.borrow())
    }

    /// Generates a `mailto:` email QR code.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError`] if validation or rendering fails.
    pub fn email(&self, data: impl Borrow<Email>) -> Result<QrCodeResult, QrCodeError> {
        self.generate_data(data.borrow())
    }

    /// Generates a `tel:` phone number QR code.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError`] if validation or rendering fails.
    pub fn phone_number(
        &self,
        data: impl Borrow<PhoneNumber>,
    ) -> Result<QrCodeResult, QrCodeError> {
        self.generate_data(data.borrow())
    }

    /// Generates an `sms:` message QR code.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError`] if validation or rendering fails.
    pub fn sms(&self, data: impl Borrow<Sms>) -> Result<QrCodeResult, QrCodeError> {
        self.generate_data(data.borrow())
    }

    /// Generates a WhatsApp click-to-chat QR code.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError`] if validation or rendering fails.
    pub fn whatsapp(&self, data: impl Borrow<WhatsApp>) -> Result<QrCodeResult, QrCodeError> {
        self.generate_data(data.borrow())
    }

    /// Generates a Telegram profile link QR code.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError`] if validation or rendering fails.
    pub fn telegram(&self, data: impl Borrow<Telegram>) -> Result<QrCodeResult, QrCodeError> {
        self.generate_data(data.borrow())
    }

    /// Generates a `geo:` coordinate QR code.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError`] if validation or rendering fails.
    pub fn geo(&self, data: impl Borrow<Geo>) -> Result<QrCodeResult, QrCodeError> {
        self.generate_data(data.borrow())
    }

    /// Generates a BIP-21 Bitcoin payment QR code.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError`] if validation or rendering fails.
    pub fn btc(&self, data: impl Borrow<Btc>) -> Result<QrCodeResult, QrCodeError> {
        self.generate_data(data.borrow())
    }

    /// Generates an EIP-681 Ethereum payment QR code.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError`] if validation or rendering fails.
    pub fn ethereum(&self, data: impl Borrow<Ethereum>) -> Result<QrCodeResult, QrCodeError> {
        self.generate_data(data.borrow())
    }

    /// Generates a MeCard contact QR code.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError`] if validation or rendering fails.
    pub fn mecard(&self, data: impl Borrow<MeCard>) -> Result<QrCodeResult, QrCodeError> {
        self.generate_data(data.borrow())
    }

    /// Generates a vCard 3.0 contact QR code.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError`] if validation or rendering fails.
    pub fn vcard(&self, data: impl Borrow<VCard>) -> Result<QrCodeResult, QrCodeError> {
        self.generate_data(data.borrow())
    }

    /// Generates an iCalendar (`VCALENDAR`/`VEVENT`) QR code.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError`] if validation or rendering fails.
    pub fn calendar_event(
        &self,
        data: impl Borrow<CalendarEvent>,
    ) -> Result<QrCodeResult, QrCodeError> {
        self.generate_data(data.borrow())
    }
}
