use std::io::Cursor;
use std::time::{Duration, Instant};

use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use linkxtr_qrcode::cache::QrCodeCache;
use linkxtr_qrcode::data_types::{
    Btc, CalendarEvent, Email, Ethereum, Geo, MeCard, PhoneNumber, Sms, Telegram, VCard, WhatsApp,
    WiFi,
};
use linkxtr_qrcode::prelude::*;

fn tiny_png_bytes() -> Vec<u8> {
    let mut img = RgbaImage::new(16, 16);
    for px in img.pixels_mut() {
        *px = Rgba([30, 64, 175, 255]);
    }
    let mut out = Vec::new();
    DynamicImage::ImageRgba8(img)
        .write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
        .unwrap();
    out
}

#[test]
fn builder_is_immutable_and_defaults_match() {
    let base = QrCode::new();
    assert_eq!(base.config().size, 200);
    assert_eq!(base.config().margin, 1);
    assert_eq!(base.config().format, Format::Svg);
    assert_eq!(base.config().error_correction, ErrorCorrectionLevel::Low);
    assert_eq!(base.config().style, Style::Square);

    let sized = base.size(400).margin(4).format(Format::Png);
    assert_eq!(base.config().size, 200);
    assert_eq!(base.config().margin, 1);
    assert_eq!(base.config().format, Format::Svg);
    assert_eq!(sized.config().size, 400);
    assert_eq!(sized.config().margin, 4);
    assert_eq!(sized.config().format, Format::Png);

    let quick = QrCode::quick("https://linkx.tr").unwrap();
    assert!(quick.is_svg());
    assert!(quick.as_str().unwrap().contains("<svg"));
}

#[test]
fn generates_all_six_formats_with_valid_headers_and_dimensions() {
    let payload = "https://linkx.tr";

    let svg = QrCode::with_size(240).generate(payload).unwrap();
    assert!(svg.is_svg());
    let svg_str = svg.as_str().unwrap();
    assert!(svg_str.starts_with("<?xml"));
    assert!(svg_str.contains(r#"width="240" height="240""#));
    assert!(svg.to_html().starts_with("<svg"));
    assert!(svg.to_data_uri().starts_with("data:image/svg+xml;base64,"));

    let png = QrCode::with_size(180)
        .format(Format::Png)
        .generate(payload)
        .unwrap();
    assert!(!png.is_svg());
    assert!(png.as_str().is_none());
    assert!(png.as_bytes().starts_with(b"\x89PNG\r\n\x1a\n"));
    let decoded_png = image::load_from_memory(png.as_bytes()).unwrap();
    assert_eq!((decoded_png.width(), decoded_png.height()), (180, 180));
    assert!(
        png.to_html()
            .starts_with(r#"<img src="data:image/png;base64,"#)
    );

    let webp = QrCode::with_size(160)
        .format(Format::Webp)
        .generate(payload)
        .unwrap();
    assert!(webp.as_bytes().starts_with(b"RIFF"));
    assert_eq!(&webp.as_bytes()[8..12], b"WEBP");
    let decoded_webp = image::load_from_memory(webp.as_bytes()).unwrap();
    assert_eq!((decoded_webp.width(), decoded_webp.height()), (160, 160));

    let jpeg = QrCode::with_size(160)
        .format(Format::Jpeg)
        .generate(payload)
        .unwrap();
    assert!(jpeg.as_bytes().starts_with(&[0xFF, 0xD8, 0xFF]));
    let decoded_jpeg = image::load_from_memory(jpeg.as_bytes()).unwrap();
    assert_eq!((decoded_jpeg.width(), decoded_jpeg.height()), (160, 160));

    let bmp = QrCode::with_size(160)
        .format(Format::Bmp)
        .generate(payload)
        .unwrap();
    assert!(bmp.as_bytes().starts_with(b"BM"));
    let decoded_bmp = image::load_from_memory(bmp.as_bytes()).unwrap();
    assert_eq!((decoded_bmp.width(), decoded_bmp.height()), (160, 160));

    let eps = QrCode::with_size(200)
        .format(Format::Eps)
        .generate(payload)
        .unwrap();
    let eps_str = eps.as_str().unwrap();
    assert!(eps_str.starts_with("%!PS-Adobe-3.0 EPSF-3.0"));
    assert!(eps_str.contains("%%BoundingBox: 0 0 200 200"));
    assert!(eps_str.contains("setrgbcolor"));
    assert!(eps_str.contains("showpage"));
}

#[test]
fn supports_styles_eyes_internal_eyes_eye_colors_and_all_gradients() {
    let styled_svg = QrCode::with_size(300)
        .style(Style::Dot, Some(0.8))
        .eye(EyeStyle::Circle)
        .internal_eye(EyeStyle::Rounded)
        .eye_color(0, Rgb::new(239, 68, 68), Some(Rgb::new(153, 27, 27)))
        .eye_color(1, Rgb::new(16, 185, 129), None)
        .eye_color(2, Rgb::new(59, 130, 246), Some(Rgb::new(30, 64, 175)))
        .generate("https://linkx.tr")
        .unwrap();

    let s = styled_svg.as_str().unwrap();
    assert!(s.contains("<circle"));
    assert!(s.contains("#ef4444"));
    assert!(s.contains("#991b1b"));
    assert!(s.contains("#10b981"));
    assert!(s.contains("#3b82f6"));
    assert!(s.contains("#1e40af"));

    let rounded = QrCode::with_size(220)
        .style(Style::Round, Some(0.7))
        .eye(EyeStyle::Rounded)
        .generate("round-test")
        .unwrap();
    assert!(rounded.as_str().unwrap().contains("rx="));

    for grad_type in [
        GradientType::Vertical,
        GradientType::Horizontal,
        GradientType::Diagonal,
        GradientType::InverseDiagonal,
        GradientType::Radial,
    ] {
        let res = QrCode::with_size(200)
            .gradient(Rgb::new(99, 102, 241), Rgb::new(236, 72, 153), grad_type)
            .format(Format::Png)
            .generate("gradient-test")
            .unwrap();
        assert!(res.as_bytes().starts_with(b"\x89PNG"));
    }
}

#[test]
fn supports_cmyk_and_gray_color_models_in_eps_and_svg() {
    let cmyk_eps = QrCode::new()
        .format(Format::Eps)
        .cmyk()
        .color(Cmyk::new(100, 0, 0, 0).unwrap())
        .generate("cmyk")
        .unwrap();
    assert!(cmyk_eps.as_str().unwrap().contains("setcmykcolor"));

    let gray_eps = QrCode::new()
        .format(Format::Eps)
        .gray(20, Some(95))
        .generate("gray")
        .unwrap();
    assert!(gray_eps.as_str().unwrap().contains("setgray"));
}

#[test]
fn supports_logo_merge_and_validates_bounds_and_image_format() {
    let logo = tiny_png_bytes();

    let svg_merged = QrCode::with_size(300)
        .error_correction(ErrorCorrectionLevel::High)
        .merge_bytes(logo.clone(), 0.25)
        .generate("https://linkx.tr")
        .unwrap();
    assert!(
        svg_merged
            .as_str()
            .unwrap()
            .contains(r#"href="data:image/png;base64,"#)
    );

    let png_merged = QrCode::with_size(300)
        .format(Format::Png)
        .error_correction(ErrorCorrectionLevel::High)
        .merge_bytes(logo.clone(), 0.25)
        .generate("https://linkx.tr")
        .unwrap();
    assert!(png_merged.as_bytes().starts_with(b"\x89PNG"));

    let eps_merged = QrCode::with_size(300)
        .format(Format::Eps)
        .merge_bytes(logo.clone(), 0.20)
        .generate("https://linkx.tr")
        .unwrap();
    assert!(eps_merged.as_str().unwrap().contains("colorimage"));

    // Bounds validation
    assert!(matches!(
        QrCode::new().merge_bytes(logo.clone(), 0.005).generate("x"),
        Err(QrCodeError::InvalidMergePercentage(_))
    ));
    assert!(matches!(
        QrCode::new().merge_bytes(logo, 0.51).generate("x"),
        Err(QrCodeError::InvalidMergePercentage(_))
    ));
    assert!(matches!(
        QrCode::new()
            .merge_bytes(b"<svg></svg>".to_vec(), 0.2)
            .generate("x"),
        Err(QrCodeError::InvalidMergeImage(_))
    ));
    assert!(matches!(
        QrCode::new()
            .merge("/nonexistent/logo.png", 0.2)
            .generate("x"),
        Err(QrCodeError::MergeImageRead { .. })
    ));
}

#[test]
fn validates_config_bounds_and_file_saving() {
    assert!(matches!(
        QrCode::with_size(0).generate("a"),
        Err(QrCodeError::InvalidSize(0))
    ));
    assert!(matches!(
        QrCode::new().style(Style::Dot, Some(1.5)).generate("a"),
        Err(QrCodeError::InvalidStyleSize(_))
    ));
    assert!(matches!(
        QrCode::new()
            .eye_color(3, Rgb::new(0, 0, 0), None)
            .generate("a"),
        Err(QrCodeError::InvalidEyeNumber(3))
    ));
    assert!(matches!(
        QrCode::new().gray(101, None).generate("a"),
        Err(QrCodeError::InvalidColorChannel {
            channel: "Gray",
            ..
        })
    ));

    let temp_dir = std::env::temp_dir().join(format!("linkxtr_qr_test_{}", std::process::id()));
    std::fs::create_dir_all(&temp_dir).unwrap();
    let out_file = temp_dir.join("qr.svg");
    let saved = QrCode::new().generate_to_file("hello", &out_file).unwrap();
    assert_eq!(std::fs::read(&out_file).unwrap(), saved.as_bytes());
    assert!(saved.etag().starts_with('"') && saved.etag().ends_with('"'));
    let _ = std::fs::remove_dir_all(&temp_dir);

    let bad_path = std::env::temp_dir()
        .join("nonexistent_dir_linkxtr_xyz")
        .join("qr.svg");
    assert!(matches!(
        saved.save_to_file(bad_path),
        Err(QrCodeError::CannotWriteFile { .. })
    ));
}

#[test]
fn cache_hits_bypasses_and_expires_by_ttl() {
    let cache = QrCodeCache::new();
    let cfg = QrCodeConfig {
        cache_enabled: true,
        cache_ttl: Some(Duration::from_secs(60)),
        ..QrCodeConfig::default()
    };

    let first = cache.get_or_render(&cfg, "cache-payload").unwrap();
    assert_eq!(cache.len(), 1);
    let key = QrCodeCache::cache_key(&cfg, "cache-payload");
    assert_eq!(cache.get(&key).unwrap().as_bytes(), first.as_bytes());

    let second = cache.get_or_render(&cfg, "cache-payload").unwrap();
    assert_eq!(first.as_bytes(), second.as_bytes());

    // Without cache bypasses storage
    let cache2 = QrCodeCache::new();
    let mut uncached = cfg.clone();
    uncached.cache_enabled = false;
    let _ = cache2.get_or_render(&uncached, "uncached").unwrap();
    assert!(cache2.is_empty());

    // TTL expiry
    let short_cache = QrCodeCache::new();
    let mut short_cfg = cfg;
    short_cfg.cache_ttl = Some(Duration::from_millis(15));
    let _ = short_cache.get_or_render(&short_cfg, "expiring").unwrap();
    let short_key = QrCodeCache::cache_key(&short_cfg, "expiring");
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(30) {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(short_cache.get(&short_key).is_none());

    // Fluent cache/without_cache on QrCode
    let cached_qr = QrCode::new().cache(Duration::from_secs(30));
    assert!(cached_qr.config().cache_enabled);
    assert!(!cached_qr.without_cache().config().cache_enabled);
}

#[test]
fn convenience_data_type_methods_generate_qr_codes() {
    let qr = QrCode::with_size(150);
    assert!(qr.wifi(WiFi::new("Office").unwrap()).unwrap().is_svg());
    assert!(
        qr.email(Email::new("hi@linkx.tr").unwrap())
            .unwrap()
            .is_svg()
    );
    assert!(
        qr.phone_number(PhoneNumber::new("+15551234567").unwrap())
            .unwrap()
            .is_svg()
    );
    assert!(qr.sms(Sms::new("+15551234567").unwrap()).unwrap().is_svg());
    assert!(
        qr.whatsapp(WhatsApp::new("+15551234567").unwrap())
            .unwrap()
            .is_svg()
    );
    assert!(
        qr.telegram(Telegram::new("linkxtr").unwrap())
            .unwrap()
            .is_svg()
    );
    assert!(
        qr.geo(Geo::new(30.0444, 31.2357).unwrap())
            .unwrap()
            .is_svg()
    );
    assert!(
        qr.btc(Btc::new("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa", 0.5).unwrap())
            .unwrap()
            .is_svg()
    );
    assert!(
        qr.ethereum(Ethereum::new("0x71C7656EC7ab88b098defB751B7401B5f6d8976F").unwrap())
            .unwrap()
            .is_svg()
    );
    assert!(qr.mecard(MeCard::new("Khaled").unwrap()).unwrap().is_svg());
    assert!(qr.vcard(VCard::new("Khaled").unwrap()).unwrap().is_svg());
    assert!(
        qr.calendar_event(CalendarEvent::new("Launch", 100_i64, 200_i64).unwrap())
            .unwrap()
            .is_svg()
    );
}
