//! `extractRelevantContent(sanitizeContent(text), topic, tokens).text`, the pair every fetched page goes through.

use gt_core::js::{number, string_units};
use gt_core::s16::{self, U};
use gt_utils::port::{extract_relevant_content, sanitize_content};

/// The topic-relevant text of a page; the error is a matcher failure the original would throw.
pub fn relevant_text(content: &str, topic: &str, tokens: f64) -> Result<U, String> {
    let safe = sanitize_content(content.to_owned())?;
    let safe = string_units(&safe).ok_or("sanitizeContent did not return a string")?;
    let picked = extract_relevant_content(s16::string(&safe), topic.to_owned(), number(tokens))?;
    string_units(&picked["text"])
        .ok_or_else(|| "extractRelevantContent did not return text".to_owned())
}

/// `text.length`: UTF-16 code units.
pub fn js_len(text: &str) -> usize {
    text.encode_utf16().count()
}
