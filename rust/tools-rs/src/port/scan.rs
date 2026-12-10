//! `src/tools/auto-scan-fetch.ts`: dependencies matched to registry entries, and their best practices fetched.

use super::jsv::{length, map_pairs, not_callable, read, text};
use super::resolve::entry_value;
use gt_core::jsval::{prop, type_error};
use gt_core::s16::out;
use gt_tools_audit::auto_scan_fetch::{self, LibraryResult};
use gt_tools_audit::support::entry::Entry;
use serde_json::{Map, Value};
use std::sync::{Arc, Mutex, PoisonError};

/// Port of `matchDepToRegistry` (`src/tools/auto-scan-fetch.ts:20`).
pub fn match_dep_to_registry(dep_name: String) -> Result<Option<Value>, String> {
    Ok(auto_scan_fetch::match_dep_to_registry(&dep_name).map(entry_value))
}

fn result_value(r: &LibraryResult) -> Value {
    let mut map = Map::new();
    map.insert("name".into(), Value::String(r.name.clone()));
    map.insert("content".into(), out(&r.content));
    map.insert("url".into(), Value::String(r.url.clone()));
    if r.failed {
        map.insert("failed".into(), Value::Bool(true));
    }
    Value::Object(map)
}

/// `{ dep, entry }`: the entry's fields are read as the registry JSON the logic crate borrows.
/// shortcut: each call leaks its entries (the logic crate borrows them for 'static); only this shell passes entries
/// from JS, the final binary hands over the registry's own.
/// An item without an entry is a rejected `fetchOneLibrary` in the original and adds no result: `None`.
fn matched_item(item: &Value) -> Result<Option<(String, Entry)>, String> {
    let dep = text(prop(item, "dep")?)
        .map(|u| String::from_utf16_lossy(&u))
        .unwrap_or_default();
    let entry = read(item, "entry")?;
    if entry.is_null() || gt_core::js::is_undefined(&entry) {
        return Ok(None);
    }
    Ok(Some((dep, Entry::new(Box::leak(Box::new(entry))))))
}

/// Port of `fetchLibraryBatches` (`src/tools/auto-scan-fetch.ts:71`).
pub async fn fetch_library_batches(
    matched: Value,
    versions: Value,
    topic: String,
    tokens_per_lib: f64,
    results: &mut Value,
) -> Result<(), String> {
    if !length(Some(&matched))?.is_some_and(|n| n > 0.0) {
        return Ok(());
    }
    let Value::Array(list) = &matched else {
        return Err(type_error("batch.map is not a function"));
    };
    let Some(pairs) = map_pairs(Some(&versions)) else {
        return Err(not_callable(Some(&versions), "versions", "get"));
    };
    let versions: Vec<(String, String)> = pairs
        .iter()
        .filter_map(|(k, v)| {
            Some((
                String::from_utf16_lossy(&text(Some(k))?),
                String::from_utf16_lossy(&text(Some(v))?),
            ))
        })
        .collect();
    let items: Vec<_> = list
        .iter()
        .map(matched_item)
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten()
        .collect();
    let found = Arc::new(Mutex::new(Vec::new()));
    auto_scan_fetch::fetch_library_batches(
        items,
        versions,
        topic,
        tokens_per_lib,
        Arc::clone(&found),
    )
    .await;
    let found = found.lock().unwrap_or_else(PoisonError::into_inner);
    match results {
        Value::Array(list) => list.extend(found.iter().map(result_value)),
        other => return Err(not_callable(Some(other), "results", "push")),
    }
    Ok(())
}
