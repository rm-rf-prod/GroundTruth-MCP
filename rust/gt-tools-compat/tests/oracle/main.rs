//! Every input of tests/fixtures/inputs.jsonl (the app cases that reach gt_compat, gt_migration and gt_changelog, the cases
//! of the original's handler tests, real libraries answered by the frozen cache, and seeded cases that add disk-cache
//! entries) through the handlers, byte-equal with what the original returned (expected.jsonl, written by
//! tools/gen-fixtures.mjs). Each case runs in its own process, as the original's did: fresh caches, a fresh copy of
//! rust/fixtures (HOME and the disk cache) with the case's seed files, the hermetic GT_* environment, and no network
//! (bwrap --unshare-net). Volatile bytes (a timestamp, today's date) are compared as placeholders after a plausibility
//! check (normalize.rs). Regenerate or verify the data: see the header of tools/gen-fixtures.mjs.

mod compare;
mod normalize;
mod sandbox;

use gt_net::json_out::stringify;
use sandbox::{MARK, MARK_STRUCTURED, after, fixture_lines, run_child};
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
        Some("gt_compat") => gt_tools_compat::compat::handle(&case["args"]).await,
        Some("gt_migration") => gt_tools_compat::migration::handle(&case["args"]).await,
        Some("gt_changelog") => gt_tools_compat::changelog::handle(&case["args"]).await,
        other => panic!("unknown tool {other:?}"),
    };
    // the server drops structuredContent from these tools (STRUCTURED_TOOLS), so the wire result is the rest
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

fn handler_case(input: &str, expected: &str) -> (String, Option<String>) {
    let case: Value = serde_json::from_str(input).expect("input json");
    let want: Value = serde_json::from_str(expected).expect("expected json");
    let name = format!("{} {}", case["tool"], case["name"]);
    let seed: Vec<(String, String)> = case["seed"]
        .as_array()
        .map(|list| {
            list.iter()
                .map(|s| {
                    (
                        s["file"].as_str().unwrap_or_default().to_owned(),
                        s["body"].as_str().unwrap_or_default().to_owned(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let scratch = tempfile::tempdir().expect("scratch dir");
    let found = run_child(input, &seed, scratch.path()).and_then(|out| {
        match (after(&out, MARK), after(&out, MARK_STRUCTURED)) {
            (Some(wire), Some(structured)) => Ok((wire, structured)),
            _ => Err(format!("no result: {out}")),
        }
    });
    let tool = case["tool"].as_str().unwrap_or("?").to_owned();
    let verdict = match found {
        Err(e) => Some(format!("{name}: {e}")),
        Ok((wire, structured)) => compare::verdict(&name, &wire, &stringify(&want["result"]), true)
            .or_else(|| {
                compare::verdict(
                    &format!("{name} (structuredContent)"),
                    &structured,
                    &stringify(&want["structured"]),
                    true,
                )
            }),
    };
    (tool, verdict)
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
    // GT_ORACLE_TOOL=<tool> runs the cases of one tool only (a development shortcut; the totals are not checked)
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
    assert!(only.is_some() || handled == inputs.len());
}
