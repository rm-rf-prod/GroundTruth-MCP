//! Every input of tests/fixtures/inputs.jsonl (the app cases that reach gt_best_practices, the argument objects of the
//! original's handler tests, real topics, versions, aliases, URL and package targets and refusals) through the handler,
//! byte-equal with what the original returned (expected.jsonl, written by tools/gen-fixtures.mjs). Each case runs in its
//! own process, as the original's did: fresh caches, a fresh copy of rust/fixtures (HOME and the disk cache), the
//! hermetic GT_* environment, and no network (bwrap --unshare-net).
//! Volatile bytes (a timestamp, today's date) are compared as placeholders after a plausibility check (normalize.rs).
//! Regenerate or verify the data: see the header of tools/gen-fixtures.mjs.

mod compare;
mod normalize;
mod runs;
mod sandbox;

use gt_net::json_out::stringify;
use runs::handler_case;
use sandbox::{MARK, MARK_STRUCTURED, fixture_lines};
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
        Some("gt_best_practices") => gt_tools_bp::best_practices::handle(&case["args"]).await,
        other => panic!("unknown tool {other:?}"),
    };
    // the server drops structuredContent from every tool but gt_resolve_library, gt_batch_resolve and gt_dispatch
    // (STRUCTURED_TOOLS), so the wire result is the rest
    let mut structured = Value::Null;
    let mut wire = serde_json::Map::new();
    for (key, value) in result.as_object().cloned().unwrap_or_default() {
        if key == "structuredContent" {
            structured = value;
        } else {
            wire.insert(key, value);
        }
    }
    println!("{MARK}{}", stringify(&Value::Object(wire)));
    println!("{MARK_STRUCTURED}{}", stringify(&structured));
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
                    let (tool, v) = handler_case(input, &expected[k]);
                    compare::record(&tally, &tool, v);
                }
            });
        }
    });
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
    let handled: usize = all.values().map(|t| t.total).sum();
    assert_eq!(handled, inputs.len());
}
