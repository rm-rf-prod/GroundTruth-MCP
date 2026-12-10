//! The `version` of package.json, read as the scripts read it: any JSON value, undefined if absent.

use crate::error::JsError;
use crate::jsjson;
use crate::stat_source::read_error;
use crate::{fs_scan, json_parse};
use serde_json::Value;
use std::path::Path;

fn package(root: &Path) -> Result<Value, JsError> {
    json_parse::parse_str(&fs_scan::read(root, "package.json")?)
}

/// `JSON.parse(readFileSync(package.json)).version`.
pub fn version_value(root: &Path) -> Result<Option<Value>, JsError> {
    match package(root)? {
        Value::Null => Err(read_error("null", "version")),
        v => Ok(jsjson::plain_object(&v).and_then(|m| m.get("version").cloned())),
    }
}

/// `const { version } = JSON.parse(readFileSync(package.json))`: V8 words a null differently.
pub fn destructured_version(root: &Path) -> Result<Option<Value>, JsError> {
    match package(root)? {
        Value::Null => Err(JsError::type_error(
            "Cannot destructure property 'version' of 'JSON.parse(...)' as it is null.",
        )),
        v => Ok(jsjson::plain_object(&v).and_then(|m| m.get("version").cloned())),
    }
}

/// `version.replace` reached: only a string has it.
pub fn require_string(version: Option<&Value>) -> Result<String, JsError> {
    match version {
        Some(Value::String(s)) => Ok(s.clone()),
        None => Err(read_error("undefined", "replace")),
        Some(Value::Null) => Err(read_error("null", "replace")),
        Some(_) => Err(JsError::type_error("version.replace is not a function")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn version_must_be_a_string_where_replace_runs() {
        assert_eq!(
            require_string(Some(&json!("1.2.3"))).as_deref(),
            Ok("1.2.3")
        );
        assert_eq!(
            require_string(None).expect_err("none").message,
            "Cannot read properties of undefined (reading 'replace')"
        );
        assert_eq!(
            require_string(Some(&json!(null))).expect_err("null").class,
            "TypeError"
        );
        assert_eq!(
            require_string(Some(&json!(3))).expect_err("num").message,
            "version.replace is not a function"
        );
    }
}
