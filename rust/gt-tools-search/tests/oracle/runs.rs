//! One handler case in its child process, and the module cases in theirs.

use crate::compare::{Tally, record, verdict};
use crate::modules;
use crate::sandbox::{
    MARK, MARK_MODULE, MARK_STRUCTURED, after, all_after, fixture_lines, fixture_path, run_child,
};
use gt_net::json_out::stringify;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Mutex;

pub fn handler_case(input: &str, expected: &str) -> (String, Option<String>) {
    let case: Value = serde_json::from_str(input).expect("input json");
    let want: Value = serde_json::from_str(expected).expect("expected json");
    let name = format!("{} {}", case["tool"], case["name"]);
    let scratch = tempfile::tempdir().expect("scratch dir");
    let cwd = case["cwd"].as_str();
    let env: Vec<(String, String)> = case["env"]
        .as_object()
        .map(|m| {
            m.iter()
                .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned())))
                .collect()
        })
        .unwrap_or_default();
    let found = run_child(
        "child_case",
        "GT_ORACLE_CASE",
        input,
        cwd,
        &env,
        scratch.path(),
    )
    .and_then(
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

pub fn run_modules(tally: &Mutex<BTreeMap<String, Tally>>) {
    let cases = fixture_lines("modules.jsonl");
    let scratch = tempfile::tempdir().expect("scratch dir");
    let path = fixture_path("modules.jsonl");
    let run = run_child(
        "child_modules",
        "GT_ORACLE_MODULES",
        &path.to_string_lossy(),
        None,
        &[],
        scratch.path(),
    );
    let got = match &run {
        Ok(out) => all_after(out, MARK_MODULE),
        Err(e) => panic!("module child: {e}"),
    };
    assert_eq!(
        got.len(),
        cases.len(),
        "the module child answered {} of {} cases",
        got.len(),
        cases.len()
    );
    for (case, got) in cases.iter().zip(&got) {
        let want: Value = serde_json::from_str(case).expect("module json");
        let function = want["fn"].as_str().unwrap_or_default();
        let name = want["name"].as_str().unwrap_or_default();
        let v = verdict(
            name,
            got,
            &stringify(&want["output"]),
            modules::ordered(function),
        );
        record(tally, &format!("module {function}"), v);
    }
}
