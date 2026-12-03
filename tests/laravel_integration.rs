#![cfg(feature = "laravel")]

use std::time::Duration;

use image::{ImageBuffer, Rgba};
use laravel::Application;
use laravel::config::Env;
use laravel::container::Inject;
use laravel::http::StatusCode;
use laravel::testing::{MakesConsoleRequests, MakesHttpRequests};
use laravel::view::{Html, view};
use linkxtr_qrcode::cache::QrCodeCache;
use linkxtr_qrcode::config::QrCodeConfig;
use linkxtr_qrcode::data_types::WiFi;
use linkxtr_qrcode::enums::{ErrorCorrectionLevel, Format};
use linkxtr_qrcode::error::QrCodeError;
use linkxtr_qrcode::generator::QrCode;
use linkxtr_qrcode::laravel::QrCodeServiceProvider;
use linkxtr_qrcode::result::QrCodeResult;

async fn qr_svg_handler(qr: Inject<QrCode>) -> Result<QrCodeResult, laravel::Error> {
    qr.generate("https://linkx.tr").map_err(Into::into)
}

async fn qr_png_handler(qr: Inject<QrCode>) -> Result<QrCodeResult, laravel::Error> {
    qr.format(Format::Png)
        .size(160)
        .generate("https://linkx.tr")
        .map_err(Into::into)
}

fn build_test_app(vars: Vec<(&str, &str)>) -> Application {
    Application::configure()
        .replace_env(Env::from_iter(vars))
        .with_providers(|providers| {
            providers.add(QrCodeServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.routes(|route| {
                route.get("/qr", qr_svg_handler);
                route.get("/qr.png", qr_png_handler);
            });
        })
        .create()
}

#[test]
fn service_provider_configures_from_env_and_registers_singleton() {
    let app = build_test_app(vec![
        ("QRCODE_FORMAT", "png"),
        ("QRCODE_SIZE", "320"),
        ("QRCODE_MARGIN", "3"),
        ("QRCODE_ERROR_CORRECTION", "H"),
        ("QRCODE_CACHE_ENABLED", "true"),
        ("QRCODE_CACHE_TTL", "1200"),
        ("QRCODE_CACHE_STORE", "memory"),
    ]);

    let cfg = app.config().section::<QrCodeConfig>();
    assert_eq!(cfg.format, Format::Png);
    assert_eq!(cfg.size, 320);
    assert_eq!(cfg.margin, 3);
    assert_eq!(cfg.error_correction, ErrorCorrectionLevel::High);
    assert!(cfg.cache_enabled);
    assert_eq!(cfg.cache_ttl, Some(std::time::Duration::from_secs(1200)));
    assert_eq!(cfg.cache_store.as_deref(), Some("memory"));

    laravel::testing::__run(async {
        let injected = app.resolve::<QrCode>().await;
        assert_eq!(injected.config().size, 320);
        assert_eq!(injected.config().format, Format::Png);
    });
}

#[test]
fn http_into_response_sets_content_type_etag_and_cache_control() {
    let app = build_test_app(vec![]);

    laravel::testing::__run(async {
        let svg_resp = app.get("/qr").await;
        svg_resp.assert_status(StatusCode::OK);
        svg_resp.assert_header("content-type", "image/svg+xml");
        svg_resp.assert_header("cache-control", "private, max-age=86400");
        svg_resp.assert_header_present("etag");
        svg_resp.assert_see("<svg");

        let png_resp = app.get("/qr.png").await;
        png_resp.assert_status(StatusCode::OK);
        png_resp.assert_header("content-type", "image/png");
        png_resp.assert_header("cache-control", "private, max-age=86400");
        png_resp.assert_header_present("etag");
        assert!(png_resp.text().contains("PNG"));
    });
}

#[test]
fn artisan_qrcode_generate_command_prints_and_writes_files() {
    let app = build_test_app(vec![]);
    let temp_dir = std::env::temp_dir().join(format!("linkxtr_laravel_cli_{}", std::process::id()));
    std::fs::create_dir_all(&temp_dir).unwrap();
    let out_path = temp_dir.join("cli.png");
    let out_str = out_path.to_string_lossy().into_owned();

    laravel::testing::__run(async {
        app.command("qrcode:generate https://linkx.tr --size 180 --style dot --eye circle --color '#1e40af' --bg '#ffffff'")
            .await
            .assert_successful()
            .assert_output_contains("<svg");

        let cmd = format!(
            "qrcode:generate https://linkx.tr --output '{out_str}' --format png --size 180 --margin 2 --error-correction H"
        );
        app.command(&cmd)
            .await
            .assert_successful()
            .assert_output_contains("QR code saved to");
    });

    let bytes = std::fs::read(&out_path).unwrap();
    assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    let decoded = image::load_from_memory(&bytes).unwrap();
    assert_eq!((decoded.width(), decoded.height()), (180, 180));
    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn artisan_qrcode_generate_supports_gradient_and_merge_flags() {
    let app = build_test_app(vec![]);
    let temp_dir =
        std::env::temp_dir().join(format!("linkxtr_laravel_cli_style_{}", std::process::id()));
    std::fs::create_dir_all(&temp_dir).unwrap();

    let logo_path = temp_dir.join("logo.png");
    let logo = ImageBuffer::from_pixel(24, 24, Rgba([255_u8, 0, 0, 255]));
    logo.save(&logo_path).unwrap();
    let logo_str = logo_path.to_string_lossy().into_owned();

    let out_png = temp_dir.join("merged.png");
    let out_png_str = out_png.to_string_lossy().into_owned();

    laravel::testing::__run(async {
        app.command(
            "qrcode:generate https://linkx.tr --gradient-start '#0f5c54' --gradient-end '#38bdf8' --gradient-type diagonal",
        )
        .await
        .assert_successful()
        .assert_output_contains("<linearGradient");

        app.command(
            "qrcode:generate https://linkx.tr --gradient-start '#0f5c54' --gradient-end '#38bdf8'",
        )
        .await
        .assert_successful()
        .assert_output_contains("<linearGradient");

        let merge_cmd = format!(
            "qrcode:generate https://linkx.tr --format png --size 220 --error-correction H --merge '{logo_str}' --merge-percentage 0.25 --output '{out_png_str}'"
        );
        app.command(&merge_cmd)
            .await
            .assert_successful()
            .assert_output_contains("QR code saved to");

        // Validation errors when flags are paired improperly
        app.command("qrcode:generate https://linkx.tr --gradient-start '#0f5c54'")
            .await
            .assert_failed();
        app.command("qrcode:generate https://linkx.tr --gradient-end '#38bdf8'")
            .await
            .assert_failed();
        app.command("qrcode:generate https://linkx.tr --gradient-type radial")
            .await
            .assert_failed();
        app.command("qrcode:generate https://linkx.tr --merge-percentage 0.25")
            .await
            .assert_failed();
    });

    let bytes = std::fs::read(&out_png).unwrap();
    assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn generate_cached_and_generate_data_cached_use_laravel_cache() {
    let app = build_test_app(vec![("CACHE_STORE", "memory")]);

    laravel::testing::__run(app.scope(|| async {
        // Default store caching
        let qr = QrCode::with_size(160).cache(Duration::from_secs(600));
        let key = QrCodeCache::cache_key(qr.config(), "https://linkx.tr/cached");

        assert!(!laravel::cache::has(&key).await.unwrap());
        let first = qr.generate_cached("https://linkx.tr/cached").await.unwrap();
        assert!(laravel::cache::has(&key).await.unwrap());

        let second = qr.generate_cached("https://linkx.tr/cached").await.unwrap();
        assert_eq!(first, second);

        // DataType caching
        let wifi = WiFi::new("LinkxtrGuest")
            .unwrap()
            .encryption("WPA2")
            .unwrap()
            .password("secret123")
            .unwrap();
        let wifi_payload = linkxtr_qrcode::data_types::DataType::payload(&wifi).unwrap();
        let wifi_key = QrCodeCache::cache_key(qr.config(), &wifi_payload);
        let wifi_res = qr.generate_data_cached(&wifi).await.unwrap();
        assert!(laravel::cache::has(&wifi_key).await.unwrap());
        assert_eq!(wifi_res, qr.generate_data_cached(&wifi).await.unwrap());

        // Named store caching
        let named_qr = qr.cache_store("memory");
        let named_key = QrCodeCache::cache_key(named_qr.config(), "https://linkx.tr/named");
        let named_res = named_qr
            .generate_cached("https://linkx.tr/named")
            .await
            .unwrap();
        assert!(
            laravel::cache::store("memory")
                .unwrap()
                .has(&named_key)
                .await
                .unwrap()
        );
        assert_eq!(
            named_res,
            named_qr
                .generate_cached("https://linkx.tr/named")
                .await
                .unwrap()
        );

        // cache_enabled == false skips cache completely
        let uncached = QrCode::with_size(160).cache_store("memory").without_cache();
        let uncached_key = QrCodeCache::cache_key(uncached.config(), "https://linkx.tr/uncached");
        let _ = uncached
            .generate_cached("https://linkx.tr/uncached")
            .await
            .unwrap();
        assert!(!laravel::cache::has(&uncached_key).await.unwrap());

        // Unknown store returns CacheFailed error when caching is enabled
        let bad_store = QrCode::with_size(160)
            .cache(Duration::from_secs(60))
            .cache_store("nonexistent_store");
        assert!(matches!(
            bad_store.generate_cached("https://linkx.tr/bad").await,
            Err(QrCodeError::CacheFailed(_))
        ));

        // Invalid builder config propagates pending error
        let invalid_qr = QrCode::with_size(0).cache(Duration::from_secs(60));
        assert!(matches!(
            invalid_qr.generate_cached("https://linkx.tr/invalid").await,
            Err(QrCodeError::InvalidSize(0))
        ));
    }));
}

#[test]
fn qrcode_result_converts_to_laravel_html_and_renders_minijinja_helper() {
    let temp_dir =
        std::env::temp_dir().join(format!("linkxtr_laravel_views_{}", std::process::id()));
    let views_dir = temp_dir.join("resources/views");
    std::fs::create_dir_all(&views_dir).unwrap();

    std::fs::write(
        views_dir.join("qr_page.html"),
        r##"<div id="default">{{ qrcode("https://linkx.tr") }}</div><div id="png">{{ qrcode("https://linkx.tr", size=240, format="png", color="#0F5C54") }}</div><div id="styled">{{ qrcode("https://linkx.tr", margin=2, error_correction="H", style="dot", style_size=0.8, eye="circle", internal_eye="rounded", bg="#ffffff", gradient_start="#0F5C54", gradient_end="#38bdf8", gradient_type="diagonal") }}</div>"##,
    )
    .unwrap();
    std::fs::write(
        views_dir.join("qr_bad.html"),
        r##"{{ qrcode("https://linkx.tr", gradient_start="#0F5C54") }}"##,
    )
    .unwrap();
    std::fs::write(
        views_dir.join("qr_unknown_opt.html"),
        r##"{{ qrcode("https://linkx.tr", unknown_option=123) }}"##,
    )
    .unwrap();

    let base_path = temp_dir.to_string_lossy().into_owned();
    let app = Application::configure()
        .replace_env(Env::from_iter([
            ("APP_BASE_PATH", base_path.as_str()),
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
        ]))
        .with_providers(|providers| {
            providers.add(QrCodeServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/view-qr", || async { view("qr_page", ()) });
                route.get("/view-qr-bad", || async { view("qr_bad", ()) });
                route.get("/view-qr-unknown", || async { view("qr_unknown_opt", ()) });
            });
        })
        .create();

    // Direct QrCodeResult -> Html conversions
    let svg_res = QrCode::quick("https://linkx.tr").unwrap();
    let svg_html: Html = svg_res.to_view_html();
    assert!(svg_html.as_str().starts_with("<svg"));
    assert_eq!(Html::from(svg_res), svg_html);

    let png_res = QrCode::with_format(Format::Png)
        .size(120)
        .generate("https://linkx.tr")
        .unwrap();
    let png_html: Html = png_res.into();
    assert!(
        png_html
            .as_str()
            .starts_with(r#"<img src="data:image/png;base64,"#)
    );

    laravel::testing::__run(async {
        let resp = app.get("/view-qr").await;
        resp.assert_ok();
        let body = resp.text();
        assert!(body.contains(r#"<div id="default"><svg "#));
        assert!(body.contains(r#"<div id="png"><img src="data:image/png;base64,"#));
        assert!(body.contains(r#"<div id="styled"><svg "#));
        assert!(body.contains("<linearGradient"));
        assert!(!body.contains("&lt;svg"));

        app.get("/view-qr-bad")
            .await
            .assert_status(StatusCode::INTERNAL_SERVER_ERROR);
        app.get("/view-qr-unknown")
            .await
            .assert_status(StatusCode::INTERNAL_SERVER_ERROR);
    });

    let _ = std::fs::remove_dir_all(&temp_dir);
}
