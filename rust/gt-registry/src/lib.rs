//! The library registry (src/sources/registry.ts ids and aliases), dumped by tools/gen-data.mjs
//! into data/registry.json (ADR-005; gate runtime exception ADR-011). Own crate so only its users
//! (utils-rs, deps-rs) carry the embedded table; the lifted app depends on it too.

#![forbid(unsafe_code)]

use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

fn load() -> Value {
    // INFALLIBLE: embedded at build time; the test below parses it.
    serde_json::from_str(include_str!("../data/registry.json"))
        .unwrap_or_else(|e| panic!("data/registry.json does not parse: {e}"))
}

struct Registry {
    ids: HashSet<String>,
    aliases: HashSet<String>,
}

/// data/entries.json: the whole registry (LIBRARY_REGISTRY, in order) and the entry each alias
/// of data/registry.json resolves to.
struct Entries {
    list: Vec<Value>,
    by_alias: HashMap<String, usize>,
}

static REGISTRY: LazyLock<Registry> = LazyLock::new(|| {
    let v = load();
    let set = |key: &str| -> HashSet<String> {
        let items = v[key]
            .as_array()
            .unwrap_or_else(|| panic!("data/registry.json: {key} is not a list"));
        items
            .iter()
            .map(|s| {
                s.as_str()
                    .unwrap_or_else(|| panic!("data/registry.json: {key} holds a non-text entry"))
                    .to_owned()
            })
            .collect()
    };
    Registry {
        ids: set("ids"),
        aliases: set("aliases"),
    }
});

fn text<'a>(e: &'a Value, key: &str) -> Option<&'a str> {
    e[key].as_str()
}

/// The two passes of the original's byAlias: names and aliases own their keys (last entry wins),
/// then npm and pypi package names take only a free key.
fn build_entries() -> Entries {
    let v: Value = serde_json::from_str(include_str!("../data/entries.json"))
        .unwrap_or_else(|e| panic!("data/entries.json does not parse: {e}"));
    let list = v["entries"]
        .as_array()
        .unwrap_or_else(|| panic!("data/entries.json: entries is not a list"))
        .clone();
    let mut by_alias = HashMap::new();
    for (i, e) in list.iter().enumerate() {
        let aliases = e["aliases"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default();
        let names = text(e, "name")
            .into_iter()
            .chain(aliases.iter().filter_map(Value::as_str));
        for key in names {
            by_alias.insert(key.to_lowercase(), i);
        }
    }
    for (i, e) in list.iter().enumerate() {
        for key in [text(e, "npmPackage"), text(e, "pypiPackage")]
            .into_iter()
            .flatten()
        {
            if !key.is_empty() {
                by_alias.entry(key.to_lowercase()).or_insert(i);
            }
        }
    }
    Entries { list, by_alias }
}

static ENTRIES: LazyLock<Entries> = LazyLock::new(build_entries);

/// LIBRARY_REGISTRY.
pub fn entries() -> &'static [Value] {
    &ENTRIES.list
}

/// lookupByAlias(name): the registry entry (as the original holds it) the key resolves to.
pub fn lookup_alias(name: &str) -> Option<&'static Value> {
    ENTRIES
        .by_alias
        .get(&name.to_lowercase())
        .map(|i| &ENTRIES.list[*i])
}

/// lookupByAlias(name): `lowered` is name.toLowerCase().
pub fn has_alias(lowered: &str) -> bool {
    REGISTRY.aliases.contains(lowered)
}

/// lookupById(id) or lookupByAlias(name).
pub fn registry_has(name: &str, lowered: &str) -> bool {
    REGISTRY.ids.contains(name) || REGISTRY.aliases.contains(lowered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_counts_equal_the_json() {
        let reg = load();
        let count = |k: &str| {
            reg[k]
                .as_array()
                .map_or(0, |a| a.iter().collect::<HashSet<_>>().len())
        };
        assert_eq!(
            (REGISTRY.ids.len(), REGISTRY.aliases.len()),
            (count("ids"), count("aliases"))
        );
        assert!(registry_has("react", "react"));
        assert!(!registry_has("no-such-lib", "no-such-lib"));
    }

    #[test]
    fn alias_lookup_equals_the_original_owners() {
        let reg = load();
        let v: Value = serde_json::from_str(include_str!("../data/entries.json")).unwrap();
        let aliases = reg["aliases"].as_array().unwrap();
        let owners: Value = serde_json::from_str(include_str!("../data/owners.json")).unwrap();
        let owners = owners.as_array().unwrap();
        assert_eq!(aliases.len(), owners.len());
        assert_eq!(entries().len(), v["entries"].as_array().unwrap().len());
        assert_eq!(ENTRIES.by_alias.len(), aliases.len());
        for (a, o) in aliases.iter().zip(owners) {
            let want = &v["entries"][o.as_u64().unwrap() as usize];
            assert_eq!(lookup_alias(a.as_str().unwrap()), Some(want), "{a}");
        }
    }
}
