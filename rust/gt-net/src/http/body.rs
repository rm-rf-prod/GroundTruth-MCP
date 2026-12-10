//! `src/services/http/body.ts`: reading, capping and discarding response bodies.

use super::response::HttpResponse;
use crate::error::FetchError;

/// Cap on remote response bodies so an upstream cannot exhaust memory by streaming gigabytes.
pub const MAX_RESPONSE_BYTES: usize = 5 * 1024 * 1024;

/// `responseHeader(res, name)`.
pub fn response_header(res: &HttpResponse, name: &str) -> Option<String> {
    res.header(name)
}

/// `readBodyCapped(res, max)`: the body as UTF-8 text (a byte order mark is kept), `None` when it is over
/// `max` by its declared Content-Length or by the bytes streamed. A stream that fails mid-read is an
/// error, never `None`: callers negative-cache `None` for a day.
pub async fn read_body_capped(
    res: &mut HttpResponse,
    max: usize,
) -> Result<Option<String>, FetchError> {
    let declared = res
        .header("content-length")
        .map_or(f64::NAN, |v| js_number(&v));
    if declared.is_finite() && declared > max as f64 {
        return Ok(None);
    }
    Ok(res
        .bytes_capped(max)
        .await?
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned()))
}

/// `Number(header)`: the empty string is 0, anything that is not a plain decimal is NaN.
fn js_number(text: &str) -> f64 {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return 0.0;
    }
    let plain = trimmed
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'));
    if plain {
        trimmed.parse().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// `discardBody(res)`.
pub fn discard_body(res: &mut HttpResponse) {
    res.discard();
}
