use std::fmt;
use std::str::FromStr;

use laravel::view::minijinja::value::Kwargs;
use laravel::view::minijinja::{Error, ErrorKind, Value};
use laravel::view::{Html, ViewConfig};

use crate::colors::Rgb;
use crate::enums::{ErrorCorrectionLevel, EyeStyle, Format, GradientType, Style};
use crate::generator::QrCode;
use crate::result::QrCodeResult;

impl QrCodeResult {
    /// Converts this generated QR code into a safe [`laravel::view::Html`] snippet for templates.
    pub fn to_view_html(&self) -> Html {
        Html::raw(self.to_html())
    }
}

impl From<QrCodeResult> for Html {
    fn from(result: QrCodeResult) -> Self {
        result.to_view_html()
    }
}

/// Registers the `qrcode(...)` MiniJinja template function on `views`.
///
/// Templates can call `{{ qrcode("https://linkx.tr") }}` or pass keyword options such as
/// `size`, `margin`, `format`, `error_correction`, `style`, `style_size`, `eye`, `internal_eye`,
/// `color`, `bg` (or `background_color`), `gradient_start`, `gradient_end`, and `gradient_type`.
pub fn add_template_function(views: &mut ViewConfig, base_qr: QrCode) {
    views.minijinja(move |environment| {
        let base = base_qr.clone();
        environment.add_function("qrcode", move |payload: &str, options: Kwargs| {
            render_template_qrcode(&base, payload, options)
        });
    });
}

#[allow(clippy::needless_pass_by_value)] // MiniJinja passes `Kwargs` by value.
fn render_template_qrcode(
    base_qr: &QrCode,
    payload: &str,
    options: Kwargs,
) -> Result<Value, Error> {
    let mut builder = apply_template_basic_options(base_qr.clone(), &options)?;
    builder = apply_template_style_options(builder, &options)?;
    builder = apply_template_gradient_options(builder, &options)?;
    options.assert_all_used()?;

    let result = builder
        .generate(payload)
        .map_err(|err| Error::new(ErrorKind::InvalidOperation, err.to_string()))?;

    Ok(Value::from_safe_string(result.to_view_html().into_string()))
}

fn apply_template_basic_options(mut builder: QrCode, options: &Kwargs) -> Result<QrCode, Error> {
    if let Some(size) = options.get::<Option<u32>>("size")? {
        builder = builder.size(size);
    }
    if let Some(margin) = options.get::<Option<u32>>("margin")? {
        builder = builder.margin(margin);
    }
    if let Some(raw_format) = options.get::<Option<&str>>("format")? {
        builder = builder.format(parse_option::<Format>(raw_format)?);
    }
    if let Some(raw_ec) = options.get::<Option<&str>>("error_correction")? {
        builder = builder.error_correction(parse_option::<ErrorCorrectionLevel>(raw_ec)?);
    }
    Ok(builder)
}

fn apply_template_style_options(mut builder: QrCode, options: &Kwargs) -> Result<QrCode, Error> {
    let style_size = options.get::<Option<f32>>("style_size")?;
    if let Some(raw_style) = options.get::<Option<&str>>("style")? {
        builder = builder.style(parse_option::<Style>(raw_style)?, style_size);
    } else if let Some(scale) = style_size {
        builder = builder.style(builder.config().style, Some(scale));
    }

    if let Some(raw_eye) = options.get::<Option<&str>>("eye")? {
        builder = builder.eye(parse_option::<EyeStyle>(raw_eye)?);
    }
    if let Some(raw_inner) = options.get::<Option<&str>>("internal_eye")? {
        builder = builder.internal_eye(parse_option::<EyeStyle>(raw_inner)?);
    }
    if let Some(raw_color) = options.get::<Option<&str>>("color")? {
        builder = builder.color(parse_option::<Rgb>(raw_color)?);
    }

    let bg = options.get::<Option<&str>>("bg")?;
    let background_color = options.get::<Option<&str>>("background_color")?;
    if let Some(raw_bg) = bg.or(background_color) {
        builder = builder.background_color(parse_option::<Rgb>(raw_bg)?);
    }

    Ok(builder)
}

fn apply_template_gradient_options(builder: QrCode, options: &Kwargs) -> Result<QrCode, Error> {
    let start = options.get::<Option<&str>>("gradient_start")?;
    let end = options.get::<Option<&str>>("gradient_end")?;
    let kind = options.get::<Option<&str>>("gradient_type")?;

    match (start, end, kind) {
        (Some(start), Some(end), raw_kind) => {
            let start = parse_option::<Rgb>(start)?;
            let end = parse_option::<Rgb>(end)?;
            let gradient_type = match raw_kind {
                Some(raw) => parse_option::<GradientType>(raw)?,
                None => GradientType::Vertical,
            };
            Ok(builder.gradient(start, end, gradient_type))
        }
        (Some(_), None, _) | (None, Some(_), _) => Err(Error::new(
            ErrorKind::InvalidOperation,
            "both `gradient_start` and `gradient_end` must be provided together",
        )),
        (None, None, Some(_)) => Err(Error::new(
            ErrorKind::InvalidOperation,
            "`gradient_type` requires both `gradient_start` and `gradient_end`",
        )),
        (None, None, None) => Ok(builder),
    }
}

fn parse_option<T>(raw: &str) -> Result<T, Error>
where
    T: FromStr,
    T::Err: fmt::Display,
{
    raw.parse::<T>()
        .map_err(|err| Error::new(ErrorKind::InvalidOperation, err.to_string()))
}
