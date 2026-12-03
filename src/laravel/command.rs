use std::path::PathBuf;

use laravel::console::{Console, clap};
use laravel::container::Inject;

use crate::colors::Rgb;
use crate::enums::{ErrorCorrectionLevel, EyeStyle, Format, GradientType, Style};
use crate::generator::QrCode;

/// Generate a QR code from the command line (`qrcode:generate`).
#[derive(Debug, clap::Parser)]
#[command(
    name = "qrcode:generate",
    about = "Generate a QR code from the command line"
)]
pub struct GenerateQrCodeCommand {
    /// Text or URI payload to encode in the QR code.
    pub payload: String,

    /// Optional file path to save the generated QR code.
    #[arg(short = 'o', long = "output")]
    pub output: Option<PathBuf>,

    /// Output format (svg, png, eps, webp, jpeg, bmp).
    #[arg(short = 'f', long = "format")]
    pub format: Option<Format>,

    /// Output pixel size.
    #[arg(short = 's', long = "size")]
    pub size: Option<u32>,

    /// Quiet-zone margin in modules.
    #[arg(short = 'm', long = "margin")]
    pub margin: Option<u32>,

    /// Error correction level (L, M, Q, H).
    #[arg(short = 'e', long = "error-correction")]
    pub error_correction: Option<ErrorCorrectionLevel>,

    /// Data module style (square, dot, round).
    #[arg(long = "style")]
    pub style: Option<Style>,

    /// Corner eye style (square, circle, rounded).
    #[arg(long = "eye")]
    pub eye: Option<EyeStyle>,

    /// Foreground color as hex (`#RRGGBB`) or CSV (`r,g,b[,a]`).
    #[arg(short = 'c', long = "color")]
    pub color: Option<Rgb>,

    /// Background color as hex (`#RRGGBB`) or CSV (`r,g,b[,a]`).
    #[arg(short = 'b', long = "bg")]
    pub bg: Option<Rgb>,

    /// Gradient start color as hex (`#RRGGBB`) or CSV (`r,g,b[,a]`).
    #[arg(long = "gradient-start", value_name = "COLOR")]
    pub gradient_start: Option<Rgb>,

    /// Gradient end color as hex (`#RRGGBB`) or CSV (`r,g,b[,a]`).
    #[arg(long = "gradient-end", value_name = "COLOR")]
    pub gradient_end: Option<Rgb>,

    /// Gradient type (vertical, horizontal, diagonal, inverse_diagonal, radial).
    #[arg(long = "gradient-type", value_name = "TYPE")]
    pub gradient_type: Option<GradientType>,

    /// Path to a raster logo image to merge into the center of the QR code.
    #[arg(long = "merge", value_name = "PATH")]
    pub merge: Option<PathBuf>,

    /// Fraction of the QR code covered by the merged logo (0.01..=0.50, default 0.2).
    #[arg(long = "merge-percentage", value_name = "FLOAT")]
    pub merge_percentage: Option<f32>,
}

#[laravel::console::command]
impl GenerateQrCodeCommand {
    async fn handle(self, qr: Inject<QrCode>, console: &mut Console) -> laravel::Result<u8> {
        let builder = apply_base_options((*qr).clone(), &self);
        let builder = apply_gradient_and_merge(
            builder,
            self.gradient_start,
            self.gradient_end,
            self.gradient_type,
            self.merge,
            self.merge_percentage,
        )?;

        let result = builder.generate(&self.payload)?;
        if let Some(path) = self.output {
            result.save_to_file(&path)?;
            console.line(format!("QR code saved to {}", path.display()));
        } else {
            console.line(result.to_string());
        }

        Ok(0)
    }
}

fn apply_base_options(mut builder: QrCode, cmd: &GenerateQrCodeCommand) -> QrCode {
    if let Some(format) = cmd.format {
        builder = builder.format(format);
    }
    if let Some(size) = cmd.size {
        builder = builder.size(size);
    }
    if let Some(margin) = cmd.margin {
        builder = builder.margin(margin);
    }
    if let Some(ec) = cmd.error_correction {
        builder = builder.error_correction(ec);
    }
    if let Some(style) = cmd.style {
        builder = builder.style(style, None);
    }
    if let Some(eye) = cmd.eye {
        builder = builder.eye(eye);
    }
    if let Some(color) = cmd.color {
        builder = builder.color(color);
    }
    if let Some(bg) = cmd.bg {
        builder = builder.background_color(bg);
    }
    builder
}

fn apply_gradient_and_merge(
    mut builder: QrCode,
    gradient_start: Option<Rgb>,
    gradient_end: Option<Rgb>,
    gradient_type: Option<GradientType>,
    merge: Option<PathBuf>,
    merge_percentage: Option<f32>,
) -> laravel::Result<QrCode> {
    match (gradient_start, gradient_end, gradient_type) {
        (Some(start), Some(end), ty) => {
            builder = builder.gradient(start, end, ty.unwrap_or(GradientType::Vertical));
        }
        (Some(_), None, _) | (None, Some(_), _) => {
            return Err(laravel::Error::msg(
                "both --gradient-start and --gradient-end must be provided together",
            ));
        }
        (None, None, Some(_)) => {
            return Err(laravel::Error::msg(
                "--gradient-type requires both --gradient-start and --gradient-end",
            ));
        }
        (None, None, None) => {}
    }

    match (merge, merge_percentage) {
        (Some(path), pct) => {
            builder = builder.merge(path, pct.unwrap_or(0.2));
        }
        (None, Some(_)) => {
            return Err(laravel::Error::msg(
                "--merge-percentage requires --merge <PATH>",
            ));
        }
        (None, None) => {}
    }

    Ok(builder)
}
