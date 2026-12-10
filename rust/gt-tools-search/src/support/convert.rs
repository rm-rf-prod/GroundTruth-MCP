//! The snippet shapes of gt-svc (JSON values, as the extractor and the store hold them) and of the report renderers
//! (typed, gt-net): both are the JSON of the original's `Snippet` and `SnippetIndex`.

use gt_net::types::{Snippet, SnippetIndex};
use gt_svc::snippet_store::SnippetIndex as StoredIndex;
use serde_json::Value;

/// The typed snippets of a list of JSON snippets.
pub fn snippets_of(list: &[Value]) -> Result<Vec<Snippet>, String> {
    list.iter()
        .map(|s| serde_json::from_value(s.clone()).map_err(|e| e.to_string()))
        .collect()
}

/// The typed index of a stored one.
pub fn index_of(index: &StoredIndex) -> Result<SnippetIndex, String> {
    let value = serde_json::to_value(index).map_err(|e| e.to_string())?;
    serde_json::from_value(value).map_err(|e| e.to_string())
}
