//! Ecosystem rows for the coverage chart (data.mjs topEcosystems), over any JSON-shaped stats.

use crate::jsv::{
    self, R, V, at, dflt, get, iter, method, num, same_value_zero, slice, strict_eq, to_n, to_s,
    type_error,
};
use serde_json::json;

/// Top n ecosystems (extended to keep ties together) plus one "Other" row counting libraries
/// that belong to any remaining ecosystem.
pub fn top_ecosystems(stats: &V, n: &V) -> R<V> {
    let n = dflt(n, num(14.0));
    let eco = get(stats, "ecosystems")?;
    let mut cut = jsv::min(to_n(&n), to_n(&get(&eco, "length")?));
    while cut < to_n(&get(&eco, "length")?) {
        let (a, b) = (
            get(&at(&eco, cut)?, "count")?,
            get(&at(&eco, cut - 1.0)?, "count")?,
        );
        if !strict_eq(&a, &b) {
            break;
        }
        cut += 1.0;
    }
    let top = slice(&eco, "stats.ecosystems", 0.0, Some(cut))?;
    let rest = slice(&eco, "stats.ecosystems", cut, None)?;
    let rest_len = get(&rest, "length")?;
    if to_n(&rest_len) == 0.0 {
        return Ok(top);
    }
    method(&rest, "rest", "map")?;
    let labels = iter(&rest)
        .unwrap_or_default()
        .iter()
        .map(|e| get(e, "label"))
        .collect::<R<Vec<V>>>()?;
    let per_library = get(stats, "perLibrary")?;
    method(&per_library, "stats.perLibrary", "filter")?;
    let mut other_count = 0;
    for set in iter(&per_library).unwrap_or_default() {
        let items = iter(&set).ok_or_else(|| type_error("set is not iterable"))?;
        if items
            .iter()
            .any(|e| labels.iter().any(|l| same_value_zero(l, e)))
        {
            other_count += 1;
        }
    }
    let mut rows = iter(&top).unwrap_or_default();
    rows.push(json!({
        "label": format!("Other ({})", to_s(&rest_len)),
        "count": other_count,
        "other": true,
        "members": rest,
    }));
    Ok(V::Array(rows))
}
