//! The gt-utils text functions the fetch layer calls, taking and returning plain strings.
//! They only fail when the regex engine runs out of its step budget; the original would be stuck
//! on such input, so the fallback (the text unchanged, nothing extracted) is never a wrong answer.

use gt_core::js::string_units;
use gt_utils::port;
use serde_json::Value;

fn text(value: Result<Value, String>, fallback: &str) -> String {
    value.ok().and_then(|v| string_units(&v)).map_or_else(
        || fallback.to_string(),
        |units| String::from_utf16_lossy(&units),
    )
}

/// `sanitizeContent`.
pub fn sanitize_content(content: &str) -> String {
    text(port::sanitize_content(content.to_string()), content)
}

/// `looksLikeHtml(text, contentType)`.
pub fn looks_like_html(body: &str, content_type: &str) -> bool {
    port::looks_like_html(body.to_string(), Some(content_type.to_string())).unwrap_or(false)
}

/// `convertHtmlToMarkdown`.
pub fn convert_html_to_markdown(html: &str) -> String {
    text(port::convert_html_to_markdown(html.to_string()), "")
}

/// `visibleTextLength`.
pub fn visible_text_length(html: &str) -> f64 {
    port::visible_text_length(html.to_string()).unwrap_or(0.0)
}
