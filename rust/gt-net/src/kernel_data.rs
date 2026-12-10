//! The scripted runs of the original in tests/data/kernel-expected.json, made by tools/gen-kernel-expected.mts.

use crate::constants::SERVER_VERSION;
use serde_json::Value;
use std::sync::LazyLock;

/// The version the original reported when the file was recorded.
const RECORDED_VERSION: &str = "8.1.1";

static DATA: LazyLock<Value> = LazyLock::new(|| {
    let text = include_str!("../tests/data/kernel-expected.json")
        .replace(RECORDED_VERSION, SERVER_VERSION);
    serde_json::from_str(&text).unwrap_or(Value::Null)
});

/// One section of the file: `toFixed`, `circuit`, `metrics`, `outcomes` or `telemetry`.
pub(crate) fn section(name: &str) -> &'static Value {
    &DATA[name]
}

/// `steps[i]` with `results[i]`.
pub(crate) fn steps(
    section: &'static Value,
) -> impl Iterator<Item = (&'static Value, &'static Value)> {
    let steps = section["steps"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let results = section["results"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    steps.iter().zip(results.iter())
}

/// The original and the port print numbers the same way; compare the printed forms.
pub(crate) fn same(left: &Value, right: &Value) -> bool {
    crate::json_out::stringify(left) == crate::json_out::stringify(right)
}
