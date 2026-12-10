//! The type shapes of `src/types.ts` that runtime code builds, caches or prints. Field order is the
//! interface's, so serialized JSON keeps the original's key order; `undefined` fields are left out.
//! The result shapes are in `types_results`, re-exported here.

use serde::{Deserialize, Serialize, Serializer};

pub use crate::types_results::*;

/// A JS number: whole values print as integers, as `JSON.stringify` does.
pub fn js_number<S: Serializer>(n: &f64, s: S) -> Result<S::Ok, S::Error> {
    if n.fract() == 0.0 && n.abs() < (1u64 << 53) as f64 {
        s.serialize_i64(*n as i64)
    } else {
        s.serialize_f64(*n)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryEntry {
    pub id: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub description: String,
    pub docs_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub llms_txt_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub llms_full_txt_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub github_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub npm_package: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pypi_package: Option<String>,
    pub language: Vec<String>,
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub best_practices_paths: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url_patterns: Option<Vec<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MatchSource {
    Registry,
    Npm,
    Pypi,
    Github,
    Crates,
    Go,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryMatch {
    pub id: String,
    pub name: String,
    pub description: String,
    pub docs_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub llms_txt_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub llms_full_txt_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub github_url: Option<String>,
    #[serde(serialize_with = "js_number")]
    pub score: f64,
    pub source: MatchSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceType {
    #[serde(rename = "llms-txt")]
    LlmsTxt,
    #[serde(rename = "llms-full-txt")]
    LlmsFullTxt,
    #[serde(rename = "jina")]
    Jina,
    #[serde(rename = "github-readme")]
    GithubReadme,
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "npm")]
    Npm,
    #[serde(rename = "deep-fetch")]
    DeepFetch,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocResult {
    pub content: String,
    pub source_url: String,
    pub source_type: SourceType,
    pub library_id: String,
    pub topic: String,
    pub truncated: bool,
    pub cached_at: String,
}

/// `CacheEntry<T>`: a value and the epoch millisecond it expires at.
#[derive(Debug, Clone, PartialEq)]
pub struct CacheEntry<T> {
    pub data: T,
    pub expires_at: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchResult {
    pub content: String,
    pub url: String,
    pub source_type: SourceType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fetched_at: Option<String>,
}

/// The value type of the `llmsProbeCache`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LlmsProbe {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub llms_txt_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub llms_full_txt_url: Option<String>,
}
