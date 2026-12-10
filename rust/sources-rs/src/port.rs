//! The Rust port of `src/sources/`: thin wrappers over gt-sources (ADR-014). The recorded calls
//! pass wrong types too, so every parameter is a JS value and the wrapper reads it the way the
//! original does (its TypeError texts included). After changing a signature, run `rust-anything refresh`.

#![forbid(unsafe_code)]

use gt_core::{js, jsval, s16};
use serde_json::Value;

/// `value.method(...)` on a value that must be a string: the units, or the TypeError V8 throws.
fn string_receiver(v: &Value, name: &str, method: &str) -> Result<Vec<u16>, String> {
    if let Some(units) = js::string_units(v) {
        return Ok(units);
    }
    jsval::prop(v, method)?;
    Err(jsval::type_error(&format!(
        "{name}.{method} is not a function"
    )))
}

/// A parameter with a default: `undefined` takes it, anything else is read as a number.
fn number_or_default(v: &Value) -> Option<f64> {
    if js::is_undefined(v) {
        None
    } else {
        Some(jsval::to_number(Some(v)))
    }
}

/// Port of `versionDocSuffixes` (`src/sources/migration-paths.ts:29`).
pub fn version_doc_suffixes(to_version: Value) -> Result<Vec<Value>, String> {
    let units = string_receiver(&to_version, "toVersion", "replace")?;
    Ok(gt_sources::version_doc_suffixes_u16(&units)
        .iter()
        .map(|s| s16::out(s))
        .collect())
}

/// Port of `lookupById` (`src/sources/registry.ts:10802`): `Map.get` takes any key.
pub fn lookup_by_id(id: Value) -> Result<Option<Value>, String> {
    let found = js::string_units(&id).and_then(|u| gt_sources::lookup_by_id(&s16::string(&u)));
    Ok(found.cloned())
}

/// Port of `lookupByAlias` (`src/sources/registry.ts:10806`).
pub fn lookup_by_alias(name: Value) -> Result<Option<Value>, String> {
    let units = string_receiver(&name, "name", "toLowerCase")?;
    Ok(gt_sources::lookup_by_alias(&s16::string(&units)).cloned())
}

/// Port of `fuzzySearch` (`src/sources/registry.ts:10810`).
pub fn fuzzy_search(query: Value, limit: Value, min_score: Value) -> Result<Vec<Value>, String> {
    let units = string_receiver(&query, "query", "toLowerCase")?;
    let found = gt_sources::fuzzy_search(
        &s16::string(&units),
        number_or_default(&limit),
        number_or_default(&min_score),
    );
    Ok(found.into_iter().cloned().collect())
}

#[cfg(test)]
#[path = "port_tests.rs"]
mod tests;
