//! Every input of tests/fixtures/inputs.jsonl (the app cases that reach gt_get_docs, gt_compare and gt_batch_resolve,
//! the cases of the original's handler tests, real topics answered by the frozen cache) through the handlers, and
//! every case of tests/fixtures/modules.jsonl through the pub report and resolve functions, byte-equal with what the
//! original returned (expected.jsonl, modules.jsonl, written by tools/gen-fixtures.mjs). Each handler case runs in its
//! own process, as the original's did: fresh caches, a fresh copy of rust/fixtures (HOME and the disk cache), the
//! hermetic GT_* environment, and no network (bwrap --unshare-net). The module cases run in one such process.
//! Volatile bytes (a timestamp, today's date) are compared as placeholders after a plausibility check (normalize.rs).
//! Regenerate or verify the data: see the header of tools/gen-fixtures.mjs.

mod compare;
mod modules;
mod normalize;
mod parse;
mod runs;
mod sandbox;

use gt_net::json_out::stringify;
use runs::{handler_case, run_modules};
use sandbox::{MARK, MARK_MODULE, MARK_STRUCTURED, fixture_lines};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Mutex;

const LANES: usize = 8;

#[tokio::test(flavor = "multi_thread")]
#[ignore = "runs inside the child process of oracle_matches_original"]
async fn child_case() {
    let Ok(raw) = std::env::var("GT_ORACLE_CASE") else {
        return;
    };
    let case: Value = serde_json::from_str(&raw).expect("case json");
    let result = match case["tool"].as_str() {
        Some("gt_get_docs") => gt_tools_docs::docs::handle(&case["args"]).await,
        Some("gt_compare") => gt_tools_docs::compare::handle(&case["args"]).await,
        Some("gt_batch_resolve") => gt_tools_docs::batch_resolve::handle(&case["args"]).await,
        other => panic!("unknown tool {other:?}"),
    };
    // the server drops structuredContent from every tool but gt_batch_resolve (STRUCTURED_TOOLS), so the wire result
    // is the rest
    let keeps = case["tool"] == "gt_batch_resolve";
    let mut structured = Value::Null;
    let mut wire = serde_json::Map::new();
    for (key, value) in result.as_object().cloned().unwrap_or_default() {
        if key == "structuredContent" {
            structured = value.clone();
        }
        if key != "structuredContent" || keeps {
            wire.insert(key, value);
        }
    }
    println!("{MARK}{}", stringify(&Value::Object(wire)));
    println!("{MARK_STRUCTURED}{}", stringify(&structured));
}

#[test]
#[ignore = "runs inside the child process of oracle_matches_original"]
fn child_modules() {
    let Ok(path) = std::env::var("GT_ORACLE_MODULES") else {
        return;
    };
    for line in std::fs::read_to_string(path).expect("modules file").lines() {
        let case: Value = serde_json::from_str(line).expect("module json");
        let got = modules::run(case["fn"].as_str().unwrap_or_default(), &case["input"]);
        println!("{MARK_MODULE}{}", stringify(&got));
    }
}

#[test]
fn oracle_matches_original() {
    let (inputs, expected) = (
        fixture_lines("inputs.jsonl"),
        fixture_lines("expected.jsonl"),
    );
    assert_eq!(
        inputs.len(),
        expected.len(),
        "inputs and expected differ in number"
    );
    // GT_ORACLE_TOOL=<tool> runs the handler cases of one tool only (a development shortcut; the totals are not checked)
    let only = std::env::var("GT_ORACLE_TOOL").ok();
    let tally = Mutex::new(BTreeMap::<String, compare::Tally>::new());
    let next = Mutex::new(0usize);
    std::thread::scope(|scope| {
        for _ in 0..LANES {
            scope.spawn(|| {
                loop {
                    let k = {
                        let mut at = next.lock().expect("counter");
                        *at += 1;
                        *at - 1
                    };
                    let Some(input) = inputs.get(k) else { return };
                    if only
                        .as_ref()
                        .is_some_and(|t| !input.contains(&format!("\"tool\":\"{t}\"")))
                    {
                        continue;
                    }
                    let (tool, v) = handler_case(input, &expected[k]);
                    compare::record(&tally, &tool, v);
                }
            });
        }
    });
    run_modules(&tally);
    let all = tally.into_inner().expect("tally");
    for (group, t) in &all {
        println!("{group}: {}/{}", t.same, t.total);
    }
    let failures: Vec<&String> = all.values().flat_map(|t| &t.failures).collect();
    for f in &failures {
        println!("FAIL {}", f.lines().next().unwrap_or_default());
    }
    assert!(
        failures.is_empty(),
        "{} case(s) differ:\n{}",
        failures.len(),
        failures
            .iter()
            .take(12)
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    );
    let handled: usize = all
        .iter()
        .filter(|(g, _)| g.starts_with("gt_"))
        .map(|(_, t)| t.total)
        .sum();
    assert!(only.is_some() || handled == inputs.len());
}
