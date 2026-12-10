//! One handler case in its child process.

use crate::compare::verdict;
use crate::sandbox::{MARK, MARK_STRUCTURED, after, run_child};
use gt_net::json_out::stringify;
use serde_json::Value;

pub fn handler_case(input: &str, expected: &str) -> (String, Option<String>) {
    let case: Value = serde_json::from_str(input).expect("input json");
    let want: Value = serde_json::from_str(expected).expect("expected json");
    let name = format!("{} {}", case["tool"], case["name"]);
    let scratch = tempfile::tempdir().expect("scratch dir");
    let found = run_child("child_case", "GT_ORACLE_CASE", input, None, scratch.path()).and_then(
        |out| match (after(&out, MARK), after(&out, MARK_STRUCTURED)) {
            (Some(wire), Some(structured)) => Ok((wire, structured)),
            _ => Err(format!("no result: {out}")),
        },
    );
    let tool = case["tool"].as_str().unwrap_or("?").to_owned();
    let verdict_of = match found {
        Err(e) => Some(format!("{name}: {e}")),
        Ok((wire, structured)) => {
            verdict(&name, &wire, &stringify(&want["result"]), true).or_else(|| {
                verdict(
                    &format!("{name} (structuredContent)"),
                    &structured,
                    &stringify(&want["structured"]),
                    true,
                )
            })
        }
    };
    (tool, verdict_of)
}
