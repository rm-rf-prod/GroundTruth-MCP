//! Calls generated from the original's own functions: the same value or the same error, every time.

mod common;

use common::{call, error_text, json, repo_root, text, with_refs};
use gt_images::bench;
use serde_json::{Map, Value};

#[test]
fn every_generated_call_matches_the_original() {
    let mut refs = Map::new();
    refs.insert("real".into(), json("stats.json"));
    let tree = json("trees.json");
    let ok = tree
        .as_array()
        .and_then(|t| t.iter().find(|x| x["name"] == "ok"))
        .cloned()
        .unwrap_or_default();
    refs.insert("tree".into(), ok["ok"].clone());
    let file = repo_root().join("scripts/images/bench.json");
    let metrics = bench::load_bench(&file.to_string_lossy()).unwrap_or_default();
    refs.insert("bench".into(), metrics);
    let cases = json("cases.json");
    let list = cases.as_array().cloned().unwrap_or_default();
    assert!(list.len() > 700, "fixture too small: {}", list.len());
    let mut wrong = Vec::new();
    for case in &list {
        let name = case["fn"].as_str().unwrap_or_default();
        let args: Vec<Value> = case["args"]
            .as_array()
            .map(|a| a.iter().map(|x| with_refs(x, &refs)).collect())
            .unwrap_or_default();
        let got = call(name, &args);
        let ok = match (&got, case.get("ok")) {
            (Ok(v), Some(want)) => text(v) == text(want),
            (Err(e), None) => {
                *e == error_text(
                    case["error_type"].as_str().unwrap_or_default(),
                    case["error"].as_str().unwrap_or_default(),
                )
            }
            _ => false,
        };
        if !ok {
            wrong.push(format!(
                "{name}({}) gave {:?}",
                text(&case["args"]).chars().take(120).collect::<String>(),
                got.map(|v| text(&v).chars().take(160).collect::<String>())
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {} calls differ, first: {:#?}",
        wrong.len(),
        list.len(),
        &wrong[..wrong.len().min(5)]
    );
}
