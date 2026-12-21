# linkxtr-qrcode

[![Crates.io Version](https://img.shields.io/crates/v/linkxtr-qrcode)](https://crates.io/crates/linkxtr-qrcode)
[![Crates.io Total Downloads](https://img.shields.io/crates/d/linkxtr-qrcode)](https://crates.io/crates/linkxtr-qrcode)
[![docs.rs](https://docs.rs/linkxtr-qrcode/badge.svg)](https://docs.rs/linkxtr-qrcode)
[![Crates.io License](https://img.shields.io/crates/l/linkxtr-qrcode)](LICENSE)
[![CI](https://github.com/Linkxtr/linkxtr-qrcode/actions/workflows/ci.yml/badge.svg?branch=1.x)](https://github.com/Linkxtr/linkxtr-qrcode/actions/workflows/ci.yml)

A clean, modern, pure-Rust QR code generator for **Laravel for Rust**, engineered with full feature parity to [`linkxtr/laravel-qrcode`](https://github.com/Linkxtr/laravel-qrcode).

- Repository: [`https://github.com/Linkxtr/linkxtr-qrcode`](https://github.com/Linkxtr/linkxtr-qrcode)
- Documentation: [`https://docs.linkx.tr/rust/introduction`](https://docs.linkx.tr/rust/introduction)

- `#![forbid(unsafe_code)]` and zero C/Imagick/GD dependencies
- Immutable, cloneable fluent builder (`QrCode`) — safe to share via Laravel's service container
- 6 output formats: `Svg`, `Png`, `Eps`, `Webp`, `Jpeg`, `Bmp`
- Custom module styles (`Square`, `Dot`, `Round`), corner eye styles (`Square`, `Circle`, `Rounded`), composite `internal_eye`, per-eye `eye_color`, and 5 gradient types
- RGB, CMYK, and Grayscale color models (including native PostScript color operators in EPS)
- Centered raster logo overlay (`merge` / `merge_bytes`)
- 12 built-in structured `DataType` payloads (`WiFi`, `VCard`, `MeCard`, `Email`, `Sms`, `PhoneNumber`, `WhatsApp`, `Telegram`, `Geo`, `Btc`, `Ethereum`, `CalendarEvent`) plus `qrcode_datatype!` for custom types
- Thread-safe in-memory TTL cache (`cache(Duration)` / `without_cache()`) and async `laravel::cache` integration (`generate_cached()`, `generate_data_cached()`, `.cache_store(...)`)
- First-class **Laravel for Rust** integration (`QrCodeServiceProvider`, `Inject<QrCode>`, `IntoResponse`, MiniJinja `{{ qrcode(...) }}` helper, `Html` conversion, and `qrcode:generate` Artisan command)

---

## Installation

### With Laravel for Rust (default)

```bash
cargo add linkxtr-qrcode
```

### Standalone (without `laravel-rust`)

```bash
cargo add linkxtr-qrcode --no-default-features
```

---

## Laravel for Rust Integration

### 1. Register `QrCodeServiceProvider`

```rust
use std::process::ExitCode;

use laravel::Application;
use laravel::container::Inject;
use laravel::routing::Router;
use linkxtr_qrcode::prelude::*;

async fn qr_handler(qr: Inject<QrCode>) -> laravel::Result<QrCodeResult> {
    let result = qr
        .size(300)
        .color(Rgb::from_hex("#1e40af").map_err(anyhow::Error::from)?)
        .error_correction(ErrorCorrectionLevel::High)
        .generate("https://linkx.tr")
        .map_err(anyhow::Error::from)?;

    Ok(result)
}

fn web(route: &mut Router) {
    route.get("/qr", qr_handler);
}

fn main() -> ExitCode {
    Application::configure()
        .with_providers(|providers| {
            providers.add(QrCodeServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(web);
        })
        .run()
}
```

Returning `QrCodeResult` directly from a handler automatically produces an HTTP `200 OK` response with:
- `Content-Type` matching the format (`image/svg+xml`, `image/png`, `image/webp`, `image/jpeg`, `image/bmp`, or `application/postscript`)
- `ETag` (quoted SHA-256 digest)
- `Cache-Control: private, max-age=86400`

### 2. Environment Configuration

`QrCodeServiceProvider` reads the following optional environment variables:

| Variable | Default | Description |
| :--- | :--- | :--- |
| `QRCODE_FORMAT` | `svg` | Default output format (`svg`, `png`, `eps`, `webp`, `jpeg`, `bmp`) |
| `QRCODE_SIZE` | `200` | Default width and height in pixels |
| `QRCODE_MARGIN` | `1` | Default quiet-zone margin in modules |
| `QRCODE_ERROR_CORRECTION` | `L` | Error correction level (`L`, `M`, `Q`, `H`) |
| `QRCODE_CACHE_ENABLED` | `false` | Enable caching by default |
| `QRCODE_CACHE_TTL` | `86400` | Default cache TTL in seconds (`3600` fallback for `generate_cached`) |
| `QRCODE_CACHE_STORE` | `None` | Named Laravel cache store for `generate_cached` (uses default store when unset) |

### 3. Laravel Cache Integration (`generate_cached` / `generate_data_cached`)

When `cache(Duration)` (or `QRCODE_CACHE_ENABLED=true`) is enabled, `generate_cached()` and `generate_data_cached()` persist rendered QR outputs in `laravel::cache` using a deterministic SHA-256 cache key of the configuration and payload:

```rust
use std::time::Duration;
use linkxtr_qrcode::prelude::*;

async fn cached_qr(qr: Inject<QrCode>) -> Result<QrCodeResult, QrCodeError> {
    qr.size(300)
        .cache(Duration::from_secs(3600))
        .cache_store("redis") // Optional: defaults to Laravel's default cache store
        .generate_cached("https://linkx.tr")
        .await
}
```

When `cache_enabled` is `false` (e.g. via `.without_cache()`), `generate_cached()` bypasses `laravel::cache` and renders directly.

### 4. MiniJinja View Helper & `laravel::view::Html`

`QrCodeServiceProvider` registers the `qrcode(...)` function on `ViewConfig` so `.html` MiniJinja views can render inline SVG or base64 `<img>` markup directly without manual `|safe` escaping:

```html
<!-- Default SVG output -->
{{ qrcode("https://linkx.tr") }}

<!-- Customized PNG with gradient / color options -->
{{ qrcode("https://linkx.tr", size=240, format="png", color="#0F5C54") }}
{{ qrcode("https://linkx.tr", style="dot", eye="circle", gradient_start="#0F5C54", gradient_end="#38bdf8", gradient_type="diagonal") }}
```

In Rust handlers or `View::with_html(...)`, convert any `QrCodeResult` into `laravel::view::Html` via `.to_view_html()` or `Html::from(result)`.

### 5. Artisan Console Command (`qrcode:generate`)

```bash
cargo run -- qrcode:generate "https://linkx.tr" \
  --output public/qr.png \
  --format png \
  --size 400 \
  --margin 2 \
  --error-correction H \
  --style dot \
  --eye circle \
  --color "#1e40af" \
  --bg "#ffffff" \
  --gradient-start "#0f5c54" \
  --gradient-end "#38bdf8" \
  --gradient-type diagonal \
  --merge assets/logo.png \
  --merge-percentage 0.2
```

Omit `--output` to print the generated SVG/EPS directly to stdout. Both `--gradient-start` and `--gradient-end` must be provided together (with `--gradient-type` defaulting to `vertical`), and `--merge-percentage` defaults to `0.2`.

---

## Styling, Gradients, Eyes & Logo Merge

```rust
use std::time::Duration;
use linkxtr_qrcode::prelude::*;

let svg = QrCode::with_size(320)
    .margin(2)
    .error_correction(ErrorCorrectionLevel::High)
    .style(Style::Dot, Some(0.8))
    .eye(EyeStyle::Circle)
    .internal_eye(EyeStyle::Rounded)
    .eye_color(0, Rgb::new(239, 68, 68), Some(Rgb::new(153, 27, 27)))
    .gradient(Rgb::new(99, 102, 241), Rgb::new(236, 72, 153), GradientType::Diagonal)
    .merge("assets/logo.png", 0.25)
    .cache(Duration::from_secs(3600))
    .generate("https://linkx.tr")?;

let inline_html = svg.to_html();
let data_uri = svg.to_data_uri();
svg.save_to_file("qr.svg")?;
```

---

## Structured Data Types (12 Built-in)

```rust
use linkxtr_qrcode::prelude::*;

let qr = QrCode::with_size(300);

// 1. WiFi
qr.wifi(WiFi::new("OfficeNet")?.encryption("WPA2")?.password("s3cr3t")?.hidden(false))?;

// 2. Email
qr.email(Email::new("hello@linkx.tr")?.subject("Hello")?.body("Message"))?;

// 3. PhoneNumber
qr.phone_number(PhoneNumber::new("+1 (555) 123-4567")?)?;

// 4. Sms
qr.sms(Sms::new("+15551234567")?.message("Verification: 123456"))?;

// 5. WhatsApp
qr.whatsapp(WhatsApp::new("+15551234567")?.message("Hello!"))?;

// 6. Telegram
qr.telegram(Telegram::new("@linkxtr")?)?;

// 7. Geo
qr.geo(Geo::new(30.0444, 31.2357)?.name("Cairo"))?;

// 8. BTC (BIP-21)
qr.btc(Btc::new("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa", "0.005")?.label("Donation"))?;

// 9. Ethereum (EIP-681)
qr.ethereum(Ethereum::with_amount("0x71C7656EC7ab88b098defB751B7401B5f6d8976F", 0.5)?)?;

// 10. MeCard
qr.mecard(MeCard::new("Khaled Sadek")?.phone("+15551234567").email("hi@linkx.tr"))?;

// 11. VCard (3.0)
qr.vcard(VCard::new("Khaled Sadek")?.company("Linkxtr").phone_cell("+15551234567"))?;

// 12. CalendarEvent (iCalendar)
qr.calendar_event(
    CalendarEvent::new("Release Party", "2026-12-01T18:00:00Z", "2026-12-01T20:00:00Z")?
        .location("Online"),
)?;
```

### Custom Data Types (`qrcode_datatype!`)

Define your own structured `DataType` and automatically generate a fluent `QrCode` extension trait (like PHP's `QrCode::macro(...)`):

```rust
use linkxtr_qrcode::prelude::*;

qrcode_datatype! {
    /// Custom deep-link payload.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct DeepLink {
        pub slug: String,
    }

    /// Extension trait adding `.deep_link(...)` to `QrCode`.
    pub trait DeepLinkQrExt {
        fn deep_link(&self) {
            Ok(format!("https://linkx.tr/{}", self.slug.trim()))
        }
    }
}

let svg = QrCode::with_size(240).deep_link(DeepLink { slug: "rust".into() })?;
```

---

## License

MIT License — see [LICENSE](LICENSE).
