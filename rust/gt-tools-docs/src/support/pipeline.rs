//! `sanitizeContent` and `extractRelevantContent`, the pair every fetched page goes through, with the truncation flag
//! kept (gt-tools-audit's `relevant_text` returns only the text).

use gt_core::js::string_units;
use gt_core::s16::{self, U};
use gt_utils::port::{compute_quality_score, extract_relevant_content, sanitize_content};
use serde_json::json;

/// `sanitizeContent(content)`; the error is a matcher failure the original would throw.
pub fn sanitize(content: &str) -> Result<U, String> {
    let safe = sanitize_content(content.to_owned())?;
    string_units(&safe).ok_or_else(|| "sanitizeContent did not return a string".to_owned())
}

/// `extractRelevantContent(safe, topic, tokens)`: the text and whether more matching sections were cut.
pub fn extract(safe: &[u16], topic: &str, tokens: f64) -> Result<(U, bool), String> {
    let picked = extract_relevant_content(s16::string(safe), topic.to_owned(), json!(tokens))?;
    let text = string_units(&picked["text"])
        .ok_or_else(|| "extractRelevantContent did not return text".to_owned())?;
    Ok((text, picked["truncated"].as_bool().unwrap_or(false)))
}

/// `computeQualityScore(text, topic, sourceType, targetVersions)`: the score and its hints.
pub fn quality(
    text: &[u16],
    topic: &str,
    source_type: &str,
    versions: Option<Vec<String>>,
) -> Result<(f64, Vec<String>), String> {
    let found = compute_quality_score(
        s16::string(text),
        topic.to_owned(),
        source_type.to_owned(),
        versions,
    )?;
    let hints = found["hints"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|h| h.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    Ok((found["score"].as_f64().unwrap_or(0.0), hints))
}
