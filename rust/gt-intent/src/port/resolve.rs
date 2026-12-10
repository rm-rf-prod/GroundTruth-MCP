//! resolveName: one user-supplied name to a registry entry (src/services/intent/library-detect.ts).

use super::tokens::tokenize;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::LazyLock;

static VERSION_SUFFIX: LazyLock<Rx> = LazyLock::new(|| fixed(r"@?v?\d+(?:\.\d+)*$", ""));
static SEPARATORS: LazyLock<Rx> = LazyLock::new(|| fixed(r"[\s._-]+", ""));
static ENDS_LETTER: LazyLock<Rx> = LazyLock::new(|| fixed(r"[a-z]$", ""));

fn norm_key(s: &[u16]) -> U {
    SEPARATORS.replace_all_lit(&s16::lower(s), &[])
}

/// The separator-insensitive index: the first key of each normalised form owns it.
static NORM: LazyLock<HashMap<U, &'static Value>> = LazyLock::new(|| {
    let mut index = HashMap::new();
    for e in gt_registry::entries() {
        let aliases = e["aliases"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default();
        let keys = [e["name"].as_str()]
            .into_iter()
            .chain(aliases.iter().map(Value::as_str))
            .chain([e["npmPackage"].as_str(), e["pypiPackage"].as_str()]);
        for key in keys.flatten().filter(|k| !k.is_empty()) {
            let nk = norm_key(&u(key));
            if let Some(owner) = gt_registry::lookup_alias(key)
                && nk.len() >= 2
            {
                index.entry(nk).or_insert(owner);
            }
        }
    }
    index
});

fn phrase(p: &[u16]) -> Option<&'static Value> {
    gt_registry::lookup_alias(&s16::string(p)).or_else(|| NORM.get(&norm_key(p)).copied())
}

/// "react19", "vue3", "next@15": a name with a version glued on.
fn versioned(tok: &[u16]) -> Option<&'static Value> {
    let bare = VERSION_SUFFIX.replace_first(tok, |_| vec![]);
    if bare == tok || bare.len() < 3 || !ENDS_LETTER.test(&bare) {
        return None;
    }
    phrase(&bare)
}

pub fn resolve_name(name: &str) -> Option<&'static Value> {
    let tok = tokenize(&s16::lower(&u(name))).into_iter().next()?;
    phrase(&tok).or_else(|| versioned(&tok))
}
