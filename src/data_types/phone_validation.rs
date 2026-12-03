use crate::error::QrCodeError;

/// Validates and normalizes phone numbers (allows digits, spaces, parentheses, dots, hyphens, leading `+`).
pub(crate) fn validate_phone_number(
    raw: &str,
    data_type: &'static str,
) -> Result<String, QrCodeError> {
    if raw.is_empty() {
        return Err(QrCodeError::InvalidDataTypeArgument {
            data_type,
            message: "phone number cannot be empty".to_owned(),
        });
    }

    let valid_chars = raw.chars().enumerate().all(|(idx, ch)| match ch {
        '+' => idx == 0,
        '0'..='9' | ' ' | '(' | ')' | '.' | '-' => true,
        _ => false,
    });

    if !valid_chars {
        return Err(QrCodeError::InvalidDataTypeArgument {
            data_type,
            message: format!("invalid phone number format: `{raw}`"),
        });
    }

    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '+')
        .collect();

    let digits = cleaned.strip_prefix('+').unwrap_or(&cleaned);
    if digits.is_empty() || digits.len() > 15 {
        return Err(QrCodeError::InvalidDataTypeArgument {
            data_type,
            message: format!("phone number must contain 1 to 15 digits: `{raw}`"),
        });
    }

    Ok(cleaned)
}
