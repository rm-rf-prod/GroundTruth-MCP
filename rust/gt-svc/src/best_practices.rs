//! `src/services/best-practices/`: where the best-practices text of a library comes from. One module per TypeScript
//! file; `discovery` and `fetch` call each other, as the originals do.

pub mod discovery;
pub mod escalate;
pub mod fetch;
mod fetch_rank;
pub mod race;
pub mod target;

use gt_core::js::string_units;
use gt_core::s16::{self, U};
use gt_utils::port::{extract_relevant_content, sanitize_content};
use serde_json::json;
use url::Url;

/// `new URL(docs_url).origin`: `None` where the constructor throws.
pub(crate) fn origin_of(docs_url: &str) -> Option<String> {
    Some(Url::parse(docs_url).ok()?.origin().ascii_serialization())
}

/// `extractRelevantContent(sanitizeContent(content), topic, tokens)`: the text and whether more matching sections were
/// cut. The error is a matcher failure the original throws.
pub(crate) fn extracted(content: &str, topic: &str, tokens: f64) -> Result<(U, bool), String> {
    let safe = sanitize_content(content.to_owned())?;
    let safe = string_units(&safe).ok_or("sanitizeContent did not return a string")?;
    let picked = extract_relevant_content(s16::string(&safe), topic.to_owned(), json!(tokens))?;
    let text = string_units(&picked["text"]).ok_or("extractRelevantContent did not return text")?;
    Ok((text, picked["truncated"].as_bool().unwrap_or(false)))
}
