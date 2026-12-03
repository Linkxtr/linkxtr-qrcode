//! Generated QR code output container with HTML, data URI, ETag, and file persistence helpers.

use std::fmt;
use std::fs;
use std::path::Path;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use sha2::{Digest, Sha256};

use crate::enums::Format;
use crate::error::QrCodeError;

/// Generated QR code payload bytes paired with its output [`Format`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrCodeResult {
    content: Vec<u8>,
    format: Format,
}

impl QrCodeResult {
    /// Creates a new [`QrCodeResult`] from raw encoded bytes and format.
    #[must_use]
    pub fn new(content: impl Into<Vec<u8>>, format: Format) -> Self {
        Self {
            content: content.into(),
            format,
        }
    }

    /// Returns a slice of the raw encoded output bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.content
    }

    /// Consumes the result and returns the owned output byte buffer.
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.content
    }

    /// Returns the output as UTF-8 text when the format is text-based (`Svg`, `Eps`), or `None`
    /// for binary raster formats.
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        std::str::from_utf8(&self.content).ok()
    }

    /// Returns the output [`Format`].
    #[must_use]
    pub const fn format(&self) -> Format {
        self.format
    }

    /// Returns the HTTP `Content-Type` MIME type for this QR code.
    #[must_use]
    pub const fn mime_type(&self) -> &'static str {
        self.format.mime_type()
    }

    /// Returns `true` if the output format is [`Format::Svg`].
    #[must_use]
    pub const fn is_svg(&self) -> bool {
        matches!(self.format, Format::Svg)
    }

    /// Renders an HTML-embeddable representation.
    ///
    /// For SVG, strips any leading `<?xml ...?>` declaration so it can be embedded inline in HTML.
    /// For raster/EPS formats, returns `<img src="data:...;base64,..." alt="QR Code" />`.
    #[must_use]
    pub fn to_html(&self) -> String {
        if self.is_svg()
            && let Some(svg) = self.as_str()
        {
            return strip_xml_prolog(svg).to_owned();
        }

        format!(r#"<img src="{}" alt="QR Code" />"#, self.to_data_uri())
    }

    /// Encodes the QR code as a `data:<mime>;base64,<payload>` URI.
    #[must_use]
    pub fn to_data_uri(&self) -> String {
        let encoded = STANDARD.encode(&self.content);
        format!("data:{};base64,{encoded}", self.mime_type())
    }

    /// Computes a strong quoted SHA-256 `ETag` header value for HTTP caching.
    #[must_use]
    pub fn etag(&self) -> String {
        let digest = Sha256::digest(&self.content);
        format!("\"{}\"", hex::encode(digest))
    }

    /// Writes the generated QR code bytes to `path`.
    ///
    /// # Errors
    ///
    /// Returns [`QrCodeError::CannotWriteFile`] if the parent directory does not exist or writing
    /// fails.
    pub fn save_to_file(&self, path: impl AsRef<Path>) -> Result<(), QrCodeError> {
        let target = path.as_ref();
        if let Some(parent) = target.parent()
            && !parent.as_os_str().is_empty()
            && !parent.is_dir()
        {
            return Err(QrCodeError::CannotWriteFile {
                path: target.display().to_string(),
                message: "target directory does not exist".to_owned(),
            });
        }

        fs::write(target, &self.content).map_err(|err| QrCodeError::CannotWriteFile {
            path: target.display().to_string(),
            message: err.to_string(),
        })
    }
}

impl fmt::Display for QrCodeResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.as_str() {
            Some(text) => f.write_str(text),
            None => f.write_str(&self.to_data_uri()),
        }
    }
}

fn strip_xml_prolog(svg: &str) -> &str {
    let trimmed = svg.trim_start();
    if let Some(rest) = trimmed.strip_prefix("<?xml")
        && let Some(end) = rest.find("?>")
    {
        return rest[end + 2..].trim_start();
    }
    svg
}
