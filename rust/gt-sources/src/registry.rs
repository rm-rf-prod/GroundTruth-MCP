//! src/sources/registry.ts: lookupById, lookupByAlias and fuzzySearch over the registry entries
//! (gt-registry holds the entries and the alias owners; one copy).

use crate::collate::locale_compare;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::LazyLock;

/// What fuzzySearch reads of one entry, lowercased once.
struct Row {
    entry: &'static Value,
    id: &'static str,
    name_lower: String,
    name_len: usize,
    aliases_lower: Vec<String>,
    npm_lower: Option<String>,
    tags: Vec<&'static str>,
}

fn texts(entry: &'static Value, key: &str) -> Vec<&'static str> {
    let list = entry[key].as_array().map(Vec::as_slice).unwrap_or_default();
    list.iter().filter_map(Value::as_str).collect()
}

static ROWS: LazyLock<Vec<Row>> = LazyLock::new(|| {
    gt_registry::entries()
        .iter()
        .map(|entry| {
            let name = entry["name"].as_str().unwrap_or_default();
            Row {
                entry,
                id: entry["id"].as_str().unwrap_or_default(),
                name_lower: name.to_lowercase(),
                name_len: name.encode_utf16().count(),
                aliases_lower: texts(entry, "aliases")
                    .iter()
                    .map(|a| a.to_lowercase())
                    .collect(),
                npm_lower: entry["npmPackage"].as_str().map(str::to_lowercase),
                tags: texts(entry, "tags"),
            }
        })
        .collect()
});

/// byId: the last entry with an id wins, as Map construction does.
static BY_ID: LazyLock<HashMap<&'static str, &'static Value>> =
    LazyLock::new(|| ROWS.iter().map(|r| (r.id, r.entry)).collect());

/// `lookupById(id)`: case-sensitive.
pub fn lookup_by_id(id: &str) -> Option<&'static Value> {
    BY_ID.get(id).copied()
}

/// `lookupByAlias(name)`: `name.toLowerCase()` against names, aliases, then free npm and pypi names.
pub fn lookup_by_alias(name: &str) -> Option<&'static Value> {
    gt_registry::lookup_alias(name)
}

fn score(row: &Row, q: &str) -> i64 {
    let mut score = 0;
    if row.name_lower == q {
        score += 100;
    } else if row.name_lower.starts_with(q) {
        score += 60;
    } else if row.name_lower.contains(q) {
        score += 30;
    }
    for a in &row.aliases_lower {
        if a == q {
            score += 90;
        } else if a.starts_with(q) {
            score += 50;
        } else if a.contains(q) {
            score += 20;
        }
    }
    if row.npm_lower.as_ref().is_some_and(|n| n.contains(q)) {
        score += 15;
    }
    if row.tags.iter().any(|t| t.contains(q)) {
        score += 10;
    }
    score
}

/// `list.slice(0, end)`: the length of the kept prefix (NaN is 0, a negative end counts from the back).
fn slice_len(len: usize, end: f64) -> usize {
    if end.is_nan() {
        return 0;
    }
    let end = end.trunc();
    let len_f = len as f64;
    if end < 0.0 {
        (len_f + end).max(0.0) as usize
    } else {
        end.min(len_f) as usize
    }
}

/// `fuzzySearch(query, limit = 5, minScore = 1)`: `None` is `undefined`.
pub fn fuzzy_search(
    query: &str,
    limit: Option<f64>,
    min_score: Option<f64>,
) -> Vec<&'static Value> {
    let q = query.to_lowercase();
    let min_score = min_score.unwrap_or(1.0);
    let mut scored: Vec<(&Row, i64)> = ROWS
        .iter()
        .map(|r| (r, score(r, &q)))
        .filter(|(_, s)| *s as f64 >= min_score)
        .collect();
    scored.sort_by(|(a, sa), (b, sb)| {
        sb.cmp(sa)
            .then_with(|| a.name_len.cmp(&b.name_len))
            .then_with(|| locale_compare(a.id, b.id))
    });
    let keep = slice_len(scored.len(), limit.unwrap_or(5.0));
    scored
        .into_iter()
        .take(keep)
        .map(|(r, _)| r.entry)
        .collect()
}

#[cfg(test)]
#[path = "registry_tests.rs"]
mod tests;
