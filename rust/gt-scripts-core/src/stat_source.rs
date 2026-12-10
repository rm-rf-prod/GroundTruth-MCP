//! The six counts the README, llms.txt, server.json and package.json carry, read the way JS reads
//! `stats.name`: as text, with `undefined` for a missing one and a TypeError for a null `stats`.

use crate::error::JsError;
use gt_core::jsval;
use gt_core::s16::U;
use serde_json::Value;

pub trait StatSource {
    /// `${stats.key}`.
    fn text(&self, key: &str) -> Result<U, JsError>;
}

/// The counts a run computes: all numbers, so reading one never fails.
#[derive(Debug, Clone, PartialEq)]
pub struct Stats {
    pub library_badge_size: usize,
    pub pattern_count: usize,
    pub category_count: usize,
    pub tool_count: usize,
    pub test_file_count: usize,
    /// `stats.numTotalTests ?? 0` of the vitest report: any JSON value.
    pub test_count: Value,
}

impl StatSource for Stats {
    fn text(&self, key: &str) -> Result<U, JsError> {
        let n = match key {
            "libraryBadgeSize" => self.library_badge_size,
            "patternCount" => self.pattern_count,
            "categoryCount" => self.category_count,
            "toolCount" => self.tool_count,
            "testFileCount" => self.test_file_count,
            "testCount" => return Ok(jsval::template(Some(&self.test_count))),
            _ => return Ok(jsval::template(None)),
        };
        Ok(n.to_string().encode_utf16().collect())
    }
}

/// A `stats` object as JS code would pass it: any JSON value, or undefined.
pub struct JsStats<'a>(pub Option<&'a Value>);

impl StatSource for JsStats<'_> {
    fn text(&self, key: &str) -> Result<U, JsError> {
        match self.0 {
            None => Err(read_error("undefined", key)),
            Some(Value::Null) => Err(read_error("null", key)),
            Some(v) if gt_core::js::is_undefined(v) => Err(read_error("undefined", key)),
            Some(v) => Ok(jsval::template(
                crate::jsjson::plain_object(v).and_then(|m| m.get(key)),
            )),
        }
    }
}

/// V8's text for reading a property of undefined or null.
pub fn read_error(of: &str, key: &str) -> JsError {
    JsError::type_error(format!("Cannot read properties of {of} (reading '{key}')"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gt_core::s16::string;
    use serde_json::json;

    #[test]
    fn js_stats_reads_like_property_access() {
        let v = json!({"libraryBadgeSize": 795, "toolCount": 1.5, "patternCount": null, "testCount": "x"});
        let s = JsStats(Some(&v));
        assert_eq!(string(&s.text("libraryBadgeSize").expect("n")), "795");
        assert_eq!(string(&s.text("toolCount").expect("n")), "1.5");
        assert_eq!(string(&s.text("patternCount").expect("n")), "null");
        assert_eq!(string(&s.text("categoryCount").expect("n")), "undefined");
        let null = json!(null);
        assert_eq!(
            JsStats(Some(&null))
                .text("toolCount")
                .expect_err("null")
                .message,
            "Cannot read properties of null (reading 'toolCount')"
        );
        assert_eq!(
            JsStats(None).text("toolCount").expect_err("undef").class,
            "TypeError"
        );
        assert_eq!(
            string(&JsStats(Some(&json!(7))).text("toolCount").expect("prim")),
            "undefined"
        );
    }
}
