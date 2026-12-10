//! Small JS-semantics helpers shared by the modules of this crate.

use gt_core::js::{number, number_to_string, string_units};
use gt_core::s16::{self, u};
use gt_utils::port::{extract_relevant_content, sanitize_content};
use serde_json::Value;
use url::Url;

/// `text.length`: UTF-16 code units.
pub fn js_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// `new URL(url).hostname`: `None` where the constructor throws, an empty name for a URL without a host.
pub fn hostname(url: &str) -> Option<String> {
    let parsed = Url::parse(url).ok()?;
    Some(parsed.host_str().unwrap_or_default().to_string())
}

/// `text.toLowerCase()`.
pub fn lower(text: &str) -> String {
    s16::string(&s16::lower(&u(text)))
}

/// `text.trim()`.
pub fn trimmed(text: &str) -> String {
    s16::string(s16::trim(&u(text)))
}

/// JS truthiness of a parsed JSON value.
pub fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// `String(value)` of a parsed JSON value (what a template literal makes of it).
pub fn js_string(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(items) => items.iter().map(|v| if v.is_null() { String::new() } else { js_string(v) }).collect::<Vec<_>>().join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

/// `extractRelevantContent(sanitizeContent(content), topic, tokens).text`, the pair every fetched page goes through.
/// The error is a matcher failure the original would throw.
pub fn relevant_text(content: &str, topic: &str, tokens: f64) -> Result<Vec<u16>, String> {
    let safe = sanitize_content(content.to_owned())?;
    let safe = string_units(&safe).ok_or("sanitizeContent did not return a string")?;
    let picked = extract_relevant_content(s16::string(&safe), topic.to_owned(), number(tokens))?;
    string_units(&picked["text"]).ok_or_else(|| "extractRelevantContent did not return text".to_owned())
}

/// A page text kept as UTF-16 (extraction can cut a surrogate pair) read as a Rust string.
pub fn lossy(text: &[u16]) -> String {
    s16::string(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hostname_follows_the_url_constructor() {
        assert_eq!(hostname("https://Docs.Example.com:8080/a").as_deref(), Some("docs.example.com"));
        assert_eq!(hostname("not a url"), None);
        assert_eq!(hostname("mailto:a@b.c").as_deref(), Some(""));
        assert_eq!(hostname("http://[::1]/").as_deref(), Some("[::1]"));
    }

    #[test]
    fn length_counts_utf16_units() {
        assert_eq!(js_len("a\u{1F600}"), 3);
    }
}
