//! Configuration enums for output format, error correction, styling, gradients, and color models.

mod appearance;
mod format;

pub use appearance::{ColorModel, EyeStyle, GradientType, Style};
pub use format::{ErrorCorrectionLevel, Format};
