//! Structured error types for QR code configuration, payload encoding, and rendering.

use thiserror::Error;

/// Errors returned by QR code configuration, data-type validation, rendering, and I/O.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum QrCodeError {
    /// QR code pixel size must be greater than zero.
    #[error("QR code size must be greater than 0, got {0}")]
    InvalidSize(u32),

    /// QR code quiet-zone margin exceeded the supported upper bound.
    #[error("QR code margin is invalid: {0}")]
    InvalidMargin(u32),

    /// Module style scale factor must be in `(0.0, 1.0]`.
    #[error("style size must be between 0.0 (exclusive) and 1.0 (inclusive), got {0}")]
    InvalidStyleSize(f32),

    /// Unsupported output format name.
    #[error("unsupported QR code format `{0}`; expected one of svg, png, eps, webp, jpeg, bmp")]
    InvalidFormat(String),

    /// Unsupported error correction level.
    #[error("invalid error correction level `{0}`; expected L, M, Q, or H")]
    InvalidErrorCorrection(String),

    /// Unsupported module style name.
    #[error("invalid module style `{0}`; expected square, dot, or round")]
    InvalidStyle(String),

    /// Unsupported finder eye style name.
    #[error("invalid eye style `{0}`; expected square, circle, or rounded")]
    InvalidEyeStyle(String),

    /// Unsupported gradient type name.
    #[error(
        "invalid gradient type `{0}`; expected vertical, horizontal, diagonal, inverse_diagonal, or radial"
    )]
    InvalidGradientType(String),

    /// Unsupported color model name.
    #[error("invalid color model `{0}`; expected rgb, cmyk, or gray")]
    InvalidColorModel(String),

    /// Invalid hexadecimal color string.
    #[error("invalid hex color `{0}`; expected #RGB, RGB, #RRGGBB, or RRGGBB")]
    InvalidHexColor(String),

    /// Invalid generic color string format.
    #[error("invalid color format `{0}`; expected hex (#RRGGBB) or CSV (r,g,b[,a])")]
    InvalidColorFormat(String),

    /// Color channel value outside allowed range.
    #[error("{channel} channel must be between {min} and {max}, got {value}")]
    InvalidColorChannel {
        /// Channel name (e.g. `"Cyan"`, `"Gray"`, `"Alpha"`).
        channel: &'static str,
        /// Minimum allowed value.
        min: u8,
        /// Maximum allowed value.
        max: u8,
        /// Provided out-of-range value.
        value: i32,
    },

    /// Eye index must be `0` (top-left), `1` (bottom-left), or `2` (top-right).
    #[error("eye index must be 0, 1, or 2, got {0}")]
    InvalidEyeNumber(usize),

    /// Logo merge percentage must be within `0.01..=0.50`.
    #[error("merge percentage must be between 0.01 and 0.50, got {0}")]
    InvalidMergePercentage(f32),

    /// Merged logo bytes could not be decoded as a supported raster image.
    #[error("invalid merge image: {0}")]
    InvalidMergeImage(String),

    /// Merged logo file could not be read from disk.
    #[error("failed to read merge image at `{path}`: {message}")]
    MergeImageRead {
        /// File path attempted.
        path: String,
        /// Underlying OS error message.
        message: String,
    },

    /// A structured data type received invalid arguments.
    #[error("invalid {data_type} argument: {message}")]
    InvalidDataTypeArgument {
        /// Name of the data type (e.g. `"WiFi"`, `"Email"`).
        data_type: &'static str,
        /// Validation failure description.
        message: String,
    },

    /// QR matrix encoding failed (for example, payload exceeds maximum QR capacity).
    #[error("failed to encode QR code matrix: {0}")]
    GenerationFailed(String),

    /// Output format rendering or rasterization failed.
    #[error("failed to render QR code: {0}")]
    RenderFailed(String),

    /// Writing the generated QR code to disk failed.
    #[error("cannot write QR code file `{path}`: {message}")]
    CannotWriteFile {
        /// Target file path.
        path: String,
        /// Underlying OS error message.
        message: String,
    },

    /// Reading from or writing to the external cache store failed.
    #[error("QR code cache operation failed: {0}")]
    CacheFailed(String),
}

impl From<std::convert::Infallible> for QrCodeError {
    fn from(value: std::convert::Infallible) -> Self {
        match value {}
    }
}
