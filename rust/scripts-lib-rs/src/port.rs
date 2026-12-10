//! The Rust port of scripts/lib/: the recorded exports are the three pure functions of
//! surface-stats.mjs. They run in the gt-scripts logic crate; this shell only reads the JSON
//! values the way JS code would, so a wrong type fails with the TypeError V8 raises.
//! The rest of scripts/lib/ (fs-scan, project-stats, readme-stats, version-sweep and the file
//! writers of surface-stats) touches the repo tree or spawns programs and lives in gt-scripts.

#![forbid(unsafe_code)]

use gt_core::{js, jsval};
use gt_scripts_core::error::JsError;
use gt_scripts_core::stat_source::{JsStats, StatSource, read_error};
use gt_scripts_core::surface_stats;
use serde_json::Value;

/// The thrown error as the bindings take it: a TypeError, RangeError or SyntaxError carries its
/// class in front, any other error is just its message.
fn fail(e: JsError) -> String {
    if e.class == "Error" {
        e.message
    } else {
        e.tagged()
    }
}

/// Reading text.replace: null and undefined throw there, a string is the receiver, any other
/// value has no such method (reported at the call, after the arguments were evaluated).
fn receiver(text: &Value) -> Result<Option<Vec<u16>>, String> {
    if text.is_null() {
        return Err(fail(read_error("null", "replace")));
    }
    if js::is_undefined(text) {
        return Err(fail(read_error("undefined", "replace")));
    }
    Ok(js::string_units(text))
}

fn not_a_function() -> String {
    fail(JsError::type_error("text.replace is not a function"))
}

/// Port of `applyLlmsStats` (scripts/lib/surface-stats.mjs:9).
pub fn apply_llms_stats(text: Value, stats: Value) -> Result<Value, String> {
    let units = receiver(&text)?;
    let source = JsStats(Some(&stats));
    source.text("libraryBadgeSize").map_err(fail)?;
    let units = units.ok_or_else(not_a_function)?;
    let out = surface_stats::apply_llms_stats(&units, &source).map_err(fail)?;
    Ok(js::utf16_string(&out))
}

/// Port of `applyServerJsonStats` (scripts/lib/surface-stats.mjs:17). JSON.parse(text) turns
/// its argument into a string first.
pub fn apply_server_json_stats(text: Value, stats: Value) -> Result<Value, String> {
    let units = jsval::template(Some(&text));
    let out =
        surface_stats::apply_server_json_stats(&units, &JsStats(Some(&stats))).map_err(fail)?;
    Ok(Value::String(out))
}

/// Port of `applyPackageJsonStats` (scripts/lib/surface-stats.mjs:27). The stats are only read
/// when the description line is there.
pub fn apply_package_json_stats(text: Value, stats: Value) -> Result<Value, String> {
    let units = receiver(&text)?.ok_or_else(not_a_function)?;
    let out =
        surface_stats::apply_package_json_stats(&units, &JsStats(Some(&stats))).map_err(fail)?;
    Ok(js::utf16_string(&out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn stats() -> Value {
        json!({"libraryBadgeSize": 795, "patternCount": 107, "categoryCount": 12, "toolCount": 14, "testFileCount": 267, "testCount": 2060})
    }

    #[test]
    fn llms_text_is_rewritten() {
        let got = apply_llms_stats(json!("700+ curated libraries\n## Tools (1)\n"), stats());
        assert_eq!(got, Ok(json!("795+ curated libraries\n## Tools (14)\n")));
    }

    #[test]
    fn errors_come_in_the_order_js_raises_them() {
        let err = |r: Result<Value, String>| r.expect_err("fails");
        assert_eq!(
            err(apply_llms_stats(Value::Null, Value::Null)),
            "TypeError: Cannot read properties of null (reading 'replace')"
        );
        assert_eq!(
            err(apply_llms_stats(js::undefined(), stats())),
            "TypeError: Cannot read properties of undefined (reading 'replace')"
        );
        assert_eq!(
            err(apply_llms_stats(json!(5), Value::Null)),
            "TypeError: Cannot read properties of null (reading 'libraryBadgeSize')"
        );
        assert_eq!(
            err(apply_llms_stats(json!(5), stats())),
            "TypeError: text.replace is not a function"
        );
        assert_eq!(
            err(apply_llms_stats(json!({"a": 1}), js::undefined())),
            "TypeError: Cannot read properties of undefined (reading 'libraryBadgeSize')"
        );
        assert_eq!(
            err(apply_package_json_stats(json!([1]), Value::Null)),
            "TypeError: text.replace is not a function"
        );
    }

    #[test]
    fn server_json_text_is_stringified_before_it_is_parsed() {
        let err = apply_server_json_stats(json!([1, 2]), stats()).expect_err("1,2 is not JSON");
        assert!(err.starts_with("SyntaxError: "), "{err}");
        assert_eq!(
            apply_server_json_stats(Value::Null, stats()),
            Err("TypeError: Cannot read properties of null (reading 'description')".into())
        );
        let long = format!("{{\"description\": \"{}\"}}", "x".repeat(101));
        let err = apply_server_json_stats(json!(long), stats()).expect_err("too long");
        assert!(
            err.starts_with("server.json description is 101 chars, max 100: "),
            "{err}"
        );
    }

    #[test]
    fn package_json_only_reads_stats_when_a_description_line_exists() {
        assert_eq!(
            apply_package_json_stats(json!("{}"), Value::Null),
            Ok(json!("{}"))
        );
        let line = "{\n  \"description\": \"MCP, 700+ libraries\"\n}";
        assert_eq!(
            apply_package_json_stats(json!(line), stats()),
            Ok(json!("{\n  \"description\": \"MCP, 795+ libraries\"\n}"))
        );
        assert!(apply_package_json_stats(json!(line), Value::Null).is_err());
    }
}
