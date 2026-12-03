use linkxtr_qrcode::data_types::{
    Btc, CalendarEvent, CalendarTimestamp, DataType, Email, Ethereum, Geo, MeCard, PhoneNumber,
    Sms, Telegram, VCard, WhatsApp, WiFi,
};
use linkxtr_qrcode::error::QrCodeError;

#[test]
fn btc_formats_and_validates() {
    let btc = Btc::new("  1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa  ", 1.5)
        .unwrap()
        .label("Satoshi Nakamoto")
        .message("Donation for project")
        .return_address("1ReturnAddressHere");

    let payload = btc.payload().unwrap();
    assert_eq!(
        payload,
        "bitcoin:1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa?amount=1.5&label=Satoshi%20Nakamoto&message=Donation%20for%20project&r=1ReturnAddressHere"
    );

    let satoshi = Btc::new("1Address", "0.00000001").unwrap();
    assert_eq!(
        satoshi.payload().unwrap(),
        "bitcoin:1Address?amount=0.00000001"
    );

    assert!(matches!(
        Btc::new("   ", 1.0),
        Err(QrCodeError::InvalidDataTypeArgument {
            data_type: "BTC",
            ..
        })
    ));
    assert!(matches!(
        Btc::new("1Addr", -0.5),
        Err(QrCodeError::InvalidDataTypeArgument {
            data_type: "BTC",
            ..
        })
    ));
    assert!(matches!(
        Btc::new("1Addr", "1.5abc"),
        Err(QrCodeError::InvalidDataTypeArgument {
            data_type: "BTC",
            ..
        })
    ));
}

#[test]
fn ethereum_formats_and_validates() {
    let addr_only = Ethereum::new("  0x71C7656EC7ab88b098defB751B7401B5f6d8976F  ").unwrap();
    assert_eq!(
        addr_only.payload().unwrap(),
        "ethereum:0x71C7656EC7ab88b098defB751B7401B5f6d8976F"
    );

    let with_float =
        Ethereum::with_amount("0x71C7656EC7ab88b098defB751B7401B5f6d8976F", 1e-18).unwrap();
    assert_eq!(
        with_float.payload().unwrap(),
        "ethereum:0x71C7656EC7ab88b098defB751B7401B5f6d8976F?amount=0.000000000000000001"
    );

    let with_str = Ethereum::with_amount("0x123", "0").unwrap();
    assert_eq!(with_str.payload().unwrap(), "ethereum:0x123?amount=0");

    assert!(Ethereum::new("").is_err());
    assert!(Ethereum::with_amount("0x123", "-1").is_err());
    assert!(Ethereum::with_amount("0x123", "1e-18").is_err());
    assert!(Ethereum::with_amount("0x123", -0.5).is_err());
}

#[test]
fn email_formats_and_validates() {
    let simple = Email::new("test@example.com").unwrap();
    assert_eq!(simple.payload().unwrap(), "mailto:test@example.com");

    let full = Email::new("test@example.com")
        .unwrap()
        .subject("Hello World")
        .body("This is the body")
        .cc("cc@example.com")
        .unwrap()
        .bcc("bcc@example.com")
        .unwrap();
    assert_eq!(
        full.payload().unwrap(),
        "mailto:test@example.com?subject=Hello%20World&body=This%20is%20the%20body&cc=cc%40example.com&bcc=bcc%40example.com"
    );

    let empty_opts = Email::new("test@example.com").unwrap().subject("").body("");
    assert_eq!(empty_opts.payload().unwrap(), "mailto:test@example.com");

    assert!(Email::new("not-an-email").is_err());
    assert!(Email::new("test@example.com").unwrap().cc("bad").is_err());
    assert!(Email::new("test@example.com").unwrap().bcc("bad").is_err());
}

#[test]
fn geo_formats_and_validates() {
    let geo = Geo::new(37.7749, -122.4194)
        .unwrap()
        .name("Golden Gate Bridge");
    assert_eq!(
        geo.payload().unwrap(),
        "geo:37.7749,-122.4194?name=Golden%20Gate%20Bridge"
    );

    assert_eq!(
        Geo::new(1e-11, -1e-11).unwrap().payload().unwrap(),
        "geo:0,0"
    );
    assert!(Geo::new(-90.0001, 0.0).is_err());
    assert!(Geo::new(90.0001, 0.0).is_err());
    assert!(Geo::new(0.0, -180.0001).is_err());
    assert!(Geo::new(0.0, 180.0001).is_err());
    assert!(Geo::new(f64::NAN, 0.0).is_err());
}

#[test]
fn phone_sms_whatsapp_telegram_format_and_validate() {
    let phone = PhoneNumber::new("+1 (555) 123-4567").unwrap();
    assert_eq!(phone.payload().unwrap(), "tel:+15551234567");
    assert!(PhoneNumber::new("").is_err());
    assert!(PhoneNumber::new("abc").is_err());
    assert!(PhoneNumber::new("1234567890123456").is_err());

    let sms = Sms::new("+1 555-123 4567").unwrap().message("Hello World!");
    assert_eq!(
        sms.payload().unwrap(),
        "sms:+15551234567?body=Hello%20World%21"
    );
    assert_eq!(
        Sms::new("15551234567")
            .unwrap()
            .message("")
            .payload()
            .unwrap(),
        "sms:15551234567"
    );

    let wa = WhatsApp::new(" +15551234567")
        .unwrap()
        .message("Hello World!");
    assert_eq!(
        wa.payload().unwrap(),
        "https://wa.me/15551234567?text=Hello%20World%21"
    );
    assert!(WhatsApp::new("   ").is_err());

    let tg = Telegram::new("  @khaledsadek  ").unwrap();
    assert_eq!(tg.payload().unwrap(), "https://t.me/khaledsadek");
    assert!(Telegram::new("abc").is_err());
    assert!(Telegram::new("1user_name").is_err());
    assert!(Telegram::new("@").is_err());
}

#[test]
fn wifi_formats_escapes_and_validates() {
    let wpa2 = WiFi::new("HomeNetwork")
        .unwrap()
        .encryption("WPA2")
        .unwrap()
        .password("Pass:Word,Here")
        .unwrap()
        .hidden(true);
    assert_eq!(
        wpa2.payload().unwrap(),
        r"WIFI:S:HomeNetwork;T:WPA;P:Pass\:Word\,Here;H:true;;"
    );

    let default_nopass = WiFi::new("Net\\Work;Name").unwrap();
    assert_eq!(
        default_nopass.payload().unwrap(),
        r"WIFI:S:Net\\Work\;Name;T:NOPASS;;"
    );

    let default_wpa = WiFi::new("Private").unwrap().password("secret").unwrap();
    assert_eq!(
        default_wpa.payload().unwrap(),
        "WIFI:S:Private;T:WPA;P:secret;;"
    );

    assert!(WiFi::new("").is_err());
    assert!(WiFi::new("Net").unwrap().encryption("WEP2").is_err());
    assert!(
        WiFi::new("Net")
            .unwrap()
            .encryption("NOPASS")
            .unwrap()
            .password("secret")
            .is_err()
    );
}

#[test]
fn mecard_and_vcard_format_and_escape() {
    let mecard = MeCard::new("Doe, John; Jr.\\")
        .unwrap()
        .phone("+15551234567")
        .address("123: Main St; Apt, 4\\")
        .url("https://example.com/path;name,param\\")
        .note("");
    assert_eq!(
        mecard.payload().unwrap(),
        r"MECARD:N:Doe, John\; Jr.\\;TEL:+15551234567;ADR:123\: Main St\; Apt\, 4\\;URL:https://example.com/path\;name,param\\;;"
    );
    assert!(MeCard::new("").is_err());

    let vcard = VCard::new("John Doe")
        .unwrap()
        .first_name("John")
        .last_name("Doe")
        .company("ACME Corp")
        .phone_cell("+15551234567")
        .note("Line1\r\nLine2;Comma,Back\\");
    assert_eq!(
        vcard.payload().unwrap(),
        "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:John Doe\r\nN:Doe;John;;;\r\nORG:ACME Corp\r\nTEL;type=CELL:+15551234567\r\nNOTE:Line1\\nLine2\\;Comma\\,Back\\\\\r\nEND:VCARD\r\n"
    );
    assert!(VCard::new("").is_err());
}

#[test]
fn calendar_event_formats_timezones_escapes_and_validates() {
    let dtstamp = CalendarTimestamp::parse("2023-10-15 08:30:00Z").unwrap();
    let event = CalendarEvent::new(
        "Main Meeting; Team, #1",
        "2023-12-01 12:00:00+02:00",
        "2023-12-01 14:00:00+02:00",
    )
    .unwrap()
    .description("Line1\r\nLine2")
    .location("Cairo")
    .uid("custom-uid\r\nINJECTED");

    assert_eq!(event.resolved_uid(), "custom-uidINJECTED");
    let rendered = event.payload_with_dtstamp(dtstamp);
    let expected = [
        "BEGIN:VCALENDAR",
        "VERSION:2.0",
        "PRODID:-//Linkxtr//LaravelQrCode//EN",
        "BEGIN:VEVENT",
        "UID:custom-uidINJECTED",
        "DTSTAMP:20231015T083000Z",
        r"SUMMARY:Main Meeting\; Team\, #1",
        r"DESCRIPTION:Line1\nLine2",
        "LOCATION:Cairo",
        "DTSTART:20231201T100000Z",
        "DTEND:20231201T120000Z",
        "END:VEVENT",
        "END:VCALENDAR",
        "",
    ]
    .join("\r\n");
    assert_eq!(rendered, expected);

    // Deterministic UID ends with @linkxtr-qrcode
    let auto_uid = CalendarEvent::new("Sync", 100_i64, 200_i64)
        .unwrap()
        .resolved_uid();
    assert!(auto_uid.ends_with("@linkxtr-qrcode"));
    assert_eq!(auto_uid.len(), 40 + "@linkxtr-qrcode".len());

    assert!(CalendarEvent::new("", 100_i64, 200_i64).is_err());
    assert!(CalendarEvent::new("Sync", 200_i64, 200_i64).is_err());
    assert!(CalendarEvent::new("Sync", 200_i64, 100_i64).is_err());
    assert!(CalendarEvent::new("Sync", "not-a-date", "2024-01-01").is_err());
}

#[derive(Debug, Clone)]
struct UpiPayment {
    vpa: String,
    name: String,
    amount: Option<f64>,
}

linkxtr_qrcode::qrcode_datatype! {
    /// Extension trait adding `.upi(...)` to `QrCode`.
    pub trait UpiQrCodeExt for UpiPayment {
        /// Encodes a UPI payment URI and generates its QR code.
        fn upi(&self) {
            if self.vpa.trim().is_empty() {
                return Err(QrCodeError::InvalidDataTypeArgument {
                    data_type: "UpiPayment",
                    message: "VPA cannot be empty".to_owned(),
                });
            }
            let mut uri = format!("upi://pay?pa={}&pn={}", self.vpa.trim(), self.name.trim());
            if let Some(amount) = self.amount {
                uri.push_str(&format!("&am={amount:.2}"));
            }
            Ok(uri)
        }
    }
}

linkxtr_qrcode::qrcode_datatype! {
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct DeepLinkPayload {
        pub slug: String,
    }

    pub trait DeepLinkQrCodeExt {
        fn deep_link(&self) -> Result<String, QrCodeError> {
            let trimmed = self.slug.trim();
            if trimmed.is_empty() {
                return Err(QrCodeError::InvalidDataTypeArgument {
                    data_type: "DeepLinkPayload",
                    message: "slug cannot be empty".to_owned(),
                });
            }
            Ok(format!("https://linkx.tr/{trimmed}"))
        }
    }
}

#[test]
fn qrcode_datatype_macro_implements_datatype_and_extension_trait() {
    use linkxtr_qrcode::prelude::*;

    let qr = QrCode::with_size(180);

    let payment = UpiPayment {
        vpa: "merchant@upi".to_owned(),
        name: "Linkxtr".to_owned(),
        amount: Some(42.5),
    };
    assert_eq!(
        payment.payload().unwrap(),
        "upi://pay?pa=merchant@upi&pn=Linkxtr&am=42.50"
    );

    let svg_borrowed = qr.upi(&payment).unwrap();
    let svg_owned = qr.upi(payment).unwrap();
    assert_eq!(svg_borrowed.as_bytes(), svg_owned.as_bytes());
    assert!(svg_owned.as_str().unwrap().contains("<svg"));

    let invalid = UpiPayment {
        vpa: "   ".to_owned(),
        name: "Test".to_owned(),
        amount: None,
    };
    assert!(matches!(
        qr.upi(invalid),
        Err(QrCodeError::InvalidDataTypeArgument {
            data_type: "UpiPayment",
            ..
        })
    ));

    let link = DeepLinkPayload {
        slug: "rust-qr".to_owned(),
    };
    assert_eq!(link.payload().unwrap(), "https://linkx.tr/rust-qr");
    let link_qr = qr.deep_link(&link).unwrap();
    assert!(link_qr.as_str().unwrap().contains("<svg"));
    assert!(
        qr.deep_link(DeepLinkPayload {
            slug: "".to_owned()
        })
        .is_err()
    );
}
