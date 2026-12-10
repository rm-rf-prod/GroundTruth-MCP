//! Every input of tests/fixtures/inputs.jsonl (the audit and scan app cases, cases of the original's handler tests,
//! real projects) through the handlers, byte-equal with what the original returned (expected.jsonl, written by
//! tools/gen-fixtures.mjs). Each case runs in its own process, as the original's did: fresh caches, a fresh copy of
//! rust/fixtures (HOME and the disk cache), the hermetic GT_* environment, and no network (bwrap --unshare-net).
//! Regenerate or verify the data: see the header of tools/gen-fixtures.mjs.

mod sandbox;

use sandbox::{MARK, MARK_STRUCTURED, fixture_lines, run_in_child};
use serde_json::Value;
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
        Some("gt_audit") => gt_tools_audit::audit::handle(&case["args"]).await,
        Some("gt_auto_scan") => gt_tools_audit::auto_scan::handle(&case["args"]).await,
        other => panic!("unknown tool {other:?}"),
    };
    // the server drops structuredContent from these two tools (guardToolHandler), so the wire result is the rest
    let mut structured = Value::Null;
    let mut wire = serde_json::Map::new();
    for (key, value) in result.as_object().cloned().unwrap_or_default() {
        if key == "structuredContent" {
            structured = value;
        } else {
            wire.insert(key, value);
        }
    }
    println!(
        "{MARK}{}",
        gt_net::json_out::stringify(&Value::Object(wire))
    );
    println!(
        "{MARK_STRUCTURED}{}",
        gt_net::json_out::stringify(&structured)
    );
}

#[derive(Default)]
struct Tally {
    total: usize,
    same: usize,
    failures: Vec<String>,
}

#[test]
fn oracle_matches_original() {
    #[cfg(unix)]
    sandbox::ensure_links();
    let (inputs, expected) = (
        fixture_lines("inputs.jsonl"),
        fixture_lines("expected.jsonl"),
    );
    assert_eq!(
        inputs.len(),
        expected.len(),
        "inputs and expected differ in number"
    );
    let tally = Mutex::new(std::collections::BTreeMap::<String, Tally>::new());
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
                    let case: Value = serde_json::from_str(input).expect("input json");
                    let want: Value = serde_json::from_str(&expected[k]).expect("expected json");
                    let scratch = tempfile::tempdir().expect("scratch dir");
                    let (want_wire, want_structured) = (
                        gt_net::json_out::stringify(&want["result"]),
                        gt_net::json_out::stringify(&want["structured"]),
                    );
                    let verdict = match run_in_child(input, scratch.path()) {
                        Ok((got, structured))
                            if got == want_wire && structured == want_structured =>
                        {
                            None
                        }
                        Ok((got, structured)) if got == want_wire => Some(format!(
                            "{}: structuredContent differs\n{}",
                            case["name"],
                            first_difference(&structured, &want_structured)
                        )),
                        Ok((got, _)) => Some(format!(
                            "{}: differs\n{}",
                            case["name"],
                            first_difference(&got, &want_wire)
                        )),
                        Err(e) => Some(format!("{}: {e}", case["name"])),
                    };
                    let mut all = tally.lock().expect("tally");
                    let t = all
                        .entry(case["tool"].as_str().unwrap_or("?").to_owned())
                        .or_default();
                    t.total += 1;
                    match verdict {
                        None => t.same += 1,
                        Some(v) => t.failures.push(v),
                    }
                }
            });
        }
    });
    let all = tally.into_inner().expect("tally");
    for (tool, t) in &all {
        println!("{tool}: {}/{}", t.same, t.total);
    }
    let failures: Vec<&String> = all.values().flat_map(|t| &t.failures).collect();
    assert!(
        failures.is_empty(),
        "{} case(s) differ:\n{}",
        failures.len(),
        failures
            .iter()
            .take(6)
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert_eq!(all.values().map(|t| t.total).sum::<usize>(), inputs.len());
}

/// Where the two answers part: the offset and a window of each around it.
fn first_difference(got: &str, want: &str) -> String {
    let at = got
        .chars()
        .zip(want.chars())
        .position(|(a, b)| a != b)
        .unwrap_or_else(|| got.chars().count().min(want.chars().count()));
    let window = |text: &str| -> String {
        text.chars()
            .skip(at.saturating_sub(150))
            .take(400)
            .collect()
    };
    format!(
        "at char {at} (got {} chars, want {})\n got: {}\nwant: {}",
        got.chars().count(),
        want.chars().count(),
        window(got),
        window(want)
    )
}
