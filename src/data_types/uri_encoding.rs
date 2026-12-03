use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

/// RFC 3986 unreserved characters are `ALPHA / DIGIT / "-" / "." / "_" / "~"`.
const RFC3986_QUERY_SET: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// Encodes query parameters using RFC 3986 (`%20` for spaces, matching `PHP_QUERY_RFC3986`).
pub(crate) fn encode_query_params(params: &[(&str, &str)]) -> String {
    params
        .iter()
        .map(|(k, v)| {
            format!(
                "{}={}",
                utf8_percent_encode(k, RFC3986_QUERY_SET),
                utf8_percent_encode(v, RFC3986_QUERY_SET)
            )
        })
        .collect::<Vec<_>>()
        .join("&")
}

/// Validates an email address using pragmatic RFC-aligned checks without pulling a regex crate.
pub(crate) fn is_valid_email(address: &str) -> bool {
    if address.is_empty() || address.len() > 320 || address.bytes().any(|b| b.is_ascii_whitespace())
    {
        return false;
    }

    let Some((local, domain)) = address.split_once('@') else {
        return false;
    };

    if local.is_empty() || local.len() > 64 || domain.is_empty() || domain.contains('@') {
        return false;
    }

    if local.starts_with('.') || local.ends_with('.') || local.contains("..") {
        return false;
    }

    let Some((_, tld)) = domain.rsplit_once('.') else {
        return false;
    };

    if tld.len() < 2 || !tld.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return false;
    }

    domain.split('.').all(|label| {
        !label.is_empty()
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    })
}
