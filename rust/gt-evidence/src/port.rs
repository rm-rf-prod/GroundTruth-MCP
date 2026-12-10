//! The Rust port of `src/utils/evidence/`: thin wrappers over gt-core's matching helpers and `render.rs`.
//! After changing a signature, run `rust-anything refresh`.

#![forbid(unsafe_code)]

pub mod render;

use gt_core::{evidence, s16};
use s16::{string, u};

/// Port of `normalizeForMatching` (`src/utils/evidence/match.ts:39`).
pub fn normalize_for_matching(text: String) -> Result<String, String> {
    Ok(string(&evidence::normalize_for_matching(&u(&text))))
}

/// Port of `countTokenHits` (`src/utils/evidence/match.ts:54`).
pub fn count_token_hits(haystack: String, token: String) -> Result<f64, String> {
    Ok(evidence::count_token_hits(&u(&haystack), &u(&token))? as f64)
}

/// Port of `stripUrlNoise` (`src/utils/evidence/match.ts:69`).
pub fn strip_url_noise(content: String) -> Result<String, String> {
    Ok(string(&evidence::strip_url_noise(&u(&content))))
}

/// Port of `extractHeadingOutline` (`src/utils/evidence/render.ts:63`).
pub fn extract_heading_outline(content: String, max: Option<f64>) -> Result<Vec<String>, String> {
    let all = render::extract_heading_outline(&u(&content), max.unwrap_or(8.0));
    Ok(all.iter().map(|h| string(h)).collect())
}

/// Port of `buildHonestMiss` (`src/utils/evidence/render.ts:77`).
pub fn build_honest_miss(opts: serde_json::Value) -> Result<serde_json::Value, String> {
    Ok(s16::out(&render::build_honest_miss(&opts)?))
}
