//! The module-level cases (tests/fixtures/modules.jsonl): the pub rendering of the GitHub code search called with the
//! inputs the original's was, answers as {text, response} or {"error": "throws"}.

use crate::parse::answer;
use gt_core::s16::out;
use gt_tools_search::examples_render::{CodeSearch, render_code_search};
use serde_json::{Value, json};

/// Every answer here is a JSON object whose key order is the original's.
pub fn ordered(_function: &str) -> bool {
    true
}

fn run_inner(function: &str, v: &Value) -> Result<Value, String> {
    match function {
        "render_code_search" => {
            let items = v["items"].as_array().cloned().unwrap_or_default();
            let (text, response) = render_code_search(&CodeSearch {
                library: v["library"].as_str().unwrap_or_default(),
                pattern: v["pattern"].as_str(),
                language: v["language"].as_str(),
                total_count: v.get("totalCount"),
                items: &items,
            })?;
            Ok(json!({ "text": out(&text), "response": response }))
        }
        other => Err(format!("unknown module function {other}")),
    }
}

/// One module case: the answer, or {"error": "throws"} where the original throws.
pub fn run(function: &str, input: &Value) -> Value {
    answer(run_inner(function, input))
}
