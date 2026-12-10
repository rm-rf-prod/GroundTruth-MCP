//! `src/services/snippet-store.ts`: snippet indexes persisted on disk, queried by topic.

use gt_net::cache::disk_doc_cache;
use gt_net::constants::cache_ttls;
use gt_net::disk_cache::DiskCache;
use gt_snippets::port::rank_snippets;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// `SnippetIndex`: the snippets of one library version and where they came from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnippetIndex {
    pub library: String,
    pub version: Option<String>,
    pub source_url: String,
    pub snippets: Vec<Value>,
    pub built_at: String,
}

/// What `query` answers: the ranked snippets and the index they came from.
#[derive(Debug, Clone, PartialEq)]
pub struct SnippetAnswer {
    pub snippets: Vec<Value>,
    pub source_url: String,
    pub built_at: String,
}

fn index_key(library: &str, version: Option<&str>) -> String {
    format!("snippets:{library}:{}", version.unwrap_or("latest"))
}

/// `SnippetStore`.
#[derive(Debug, Clone)]
pub struct SnippetStore {
    disk: DiskCache,
}

impl SnippetStore {
    pub fn new(disk: DiskCache) -> Self {
        SnippetStore { disk }
    }

    /// `snippetStore`: the store on the default disk cache.
    pub fn shared() -> Self {
        SnippetStore::new(disk_doc_cache().clone())
    }

    /// `save`: the index as JSON, for the changelog TTL.
    pub async fn save(&self, index: &SnippetIndex) -> Result<(), String> {
        let key = index_key(&index.library, index.version.as_deref());
        let text = serde_json::to_string(index).map_err(|e| e.to_string())?;
        self.disk.set(&key, text, cache_ttls::CHANGELOG).await;
        Ok(())
    }

    /// `load`: an old-schema or truncated cache file is a cache miss, so no snippets array is ever missing.
    pub async fn load(&self, library: &str, version: Option<&str>) -> Option<SnippetIndex> {
        let raw = self.disk.get(&index_key(library, version)).await.filter(|r| !r.is_empty())?;
        let parsed = gt_core::json_js::parse(&raw)?;
        let object = parsed.as_object()?;
        let text = |k: &str| object.get(k).is_some_and(Value::is_string);
        if !(text("library") && text("sourceUrl") && text("builtAt") && object.get("snippets").is_some_and(Value::is_array)) {
            return None;
        }
        serde_json::from_value(Value::clone(&parsed)).ok()
    }

    pub async fn has(&self, library: &str, version: Option<&str>) -> bool {
        self.disk.has(&index_key(library, version)).await
    }

    /// `query`: the index ranked for a topic, `Ok(None)` without an index. The error is a matcher failure the original
    /// throws.
    pub async fn query(
        &self,
        library: &str,
        version: Option<&str>,
        topic: &str,
        language: Option<&str>,
        max: f64,
    ) -> Result<Option<SnippetAnswer>, String> {
        let Some(index) = self.load(library, version).await else {
            return Ok(None);
        };
        let snippets = rank_snippets(Value::Array(index.snippets), topic.to_string(), language.map(str::to_string), Some(max))?;
        Ok(Some(SnippetAnswer { snippets, source_url: index.source_url, built_at: index.built_at }))
    }
}
