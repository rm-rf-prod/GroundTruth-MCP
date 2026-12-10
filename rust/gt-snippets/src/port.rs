//! The Rust port of `src/utils/snippets/`.
//!
//! `rust-anything diff` checks behavior against what the source recorded. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings.

#![forbid(unsafe_code)]

pub mod extract;
pub mod jsval;
pub mod rank;
pub mod render;
pub mod text;

/// Port of `normalizeLanguage` (`src/utils/snippets/extract.ts:29`).
pub fn normalize_language(raw: String) -> Result<String, String> {
    Ok(extract::normalize_language(&raw))
}

/// Port of `extractSnippets` (`src/utils/snippets/extract.ts:70`).
pub fn extract_snippets(
    content: String,
    library: String,
    source_url: String,
    version: Option<String>,
) -> Result<Vec<serde_json::Value>, String> {
    Ok(extract::extract(
        &content,
        &library,
        &source_url,
        version.as_deref(),
    ))
}

/// Port of `rankSnippets` (`src/utils/snippets/rank.ts:49`).
pub fn rank_snippets(
    snippets: serde_json::Value,
    topic: String,
    language: Option<String>,
    max: Option<f64>,
) -> Result<Vec<serde_json::Value>, String> {
    rank::rank(&snippets, &topic, language.as_deref(), max)
}

/// Port of `renderSnippets` (`src/utils/snippets/rank.ts:79`).
pub fn render_snippets(snippets: serde_json::Value) -> Result<String, String> {
    render::render(&snippets)
}
