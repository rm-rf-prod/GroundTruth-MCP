//! scripts/lib/registry-doc-maps.mjs: per-domain documentation URL shapes used to backfill registry
//! entries that lack urlPatterns or bestPracticesPaths. The tables are data/doc-maps.json, written
//! from the original by tools/gen-data.mjs (`--check` proves them equal).

use serde_json::{Map, Value};
use std::sync::OnceLock;

static TABLES: OnceLock<Map<String, Value>> = OnceLock::new();

fn tables() -> &'static Map<String, Value> {
    TABLES.get_or_init(
        || match serde_json::from_str(include_str!("../data/doc-maps.json")) {
            Ok(Value::Object(m)) => m,
            _ => Map::new(),
        },
    )
}

fn lookup(table: &str, host: &str) -> Option<Vec<String>> {
    let list = tables().get(table)?.get(host)?.as_array()?;
    Some(
        list.iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect(),
    )
}

/// URL_PATTERN_MAP[host]. A host named like an Object.prototype member is just not in the table.
pub fn url_patterns(host: &str) -> Option<Vec<String>> {
    lookup("url_pattern_map", host)
}

/// BP_PATH_MAP[host].
pub fn bp_paths(host: &str) -> Option<Vec<String>> {
    lookup("bp_path_map", host)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BP_ROWS: usize = 43;

    #[test]
    fn tables_hold_the_original_rows() {
        assert_eq!(
            url_patterns("nextjs.org"),
            Some(vec![
                "/docs/app/{slug}".into(),
                "/docs/app/building-your-application/{slug}".into()
            ])
        );
        assert_eq!(
            bp_paths("gorm.io"),
            Some(vec!["/docs/".into(), "/docs/performance.html".into()])
        );
        assert_eq!(url_patterns("constructor"), None);
        assert_eq!(bp_paths("__proto__"), None);
        assert_eq!(
            tables()["url_pattern_map"].as_object().map(Map::len),
            Some(87)
        );
        assert_eq!(
            tables()["bp_path_map"].as_object().map(Map::len),
            Some(BP_ROWS)
        );
    }
}
