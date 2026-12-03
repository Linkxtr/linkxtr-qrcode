//! Convenience re-exports for `use linkxtr_qrcode::prelude::*;`.

pub use crate::colors::{Cmyk, ColorValue, Gray, Rgb};
pub use crate::config::{EyeColorConfig, GradientConfig, MergeConfig, QrCodeConfig};
pub use crate::data_types::{
    Btc, BtcAmount, CalendarEvent, CalendarTimestamp, DataType, Email, EthAmount, Ethereum, Geo,
    MeCard, PhoneNumber, Sms, Telegram, VCard, WhatsApp, WiFi,
};
pub use crate::enums::{ColorModel, ErrorCorrectionLevel, EyeStyle, Format, GradientType, Style};
pub use crate::error::QrCodeError;
pub use crate::generator::QrCode;
#[cfg(feature = "laravel")]
pub use crate::laravel::{GenerateQrCodeCommand, QrCodeServiceProvider};
pub use crate::qrcode_datatype;
pub use crate::result::QrCodeResult;
