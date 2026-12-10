//! loadStats over source trees and loadBench over files: the same values and the same error texts as the originals.

mod common;

use common::{error_text, json, temp, text, write_tree};
use gt_images::{bench, stats};
use serde_json::Value;

fn items(name: &str) -> Vec<Value> {
    json(name).as_array().cloned().unwrap_or_default()
}

fn expected_error(case: &Value, from: &str, to: &str) -> String {
    error_text(
        case["error_type"].as_str().unwrap_or_default(),
        &case["error"].as_str().unwrap_or_default().replace(from, to),
    )
}

#[test]
fn every_tree_loads_like_the_original() {
    let trees = items("trees.json");
    assert!(trees.len() >= 27);
    for case in &trees {
        let name = case["name"].as_str().unwrap_or_default();
        let dir = temp(&format!("tree-{name}"));
        write_tree(
            &dir,
            case["files"].as_object().unwrap_or(&Default::default()),
        );
        let got = stats::load_stats(&dir);
        let root = dir.to_string_lossy().into_owned();
        match (&got, case.get("ok")) {
            (Ok(v), Some(want)) => assert_eq!(text(v), text(want), "tree {name}"),
            (Err(e), None) if case["partial"] == true => {
                assert!(e.starts_with("SyntaxError: "), "tree {name}: {e}");
            }
            (Err(e), None) => assert_eq!(*e, expected_error(case, "{root}", &root), "tree {name}"),
            _ => panic!("tree {name}: {got:?}"),
        }
    }
}

#[test]
fn every_bench_file_loads_like_the_original() {
    let benches = items("benches.json");
    assert!(benches.len() >= 20);
    let dir = temp("bench");
    for case in &benches {
        let name = case["name"].as_str().unwrap_or_default();
        let file = dir.join(format!("bench-{name}.json"));
        if let Some(body) = case["text"].as_str() {
            std::fs::write(&file, body).unwrap_or_else(|e| panic!("{e}"));
        }
        let path = file.to_string_lossy().into_owned();
        let got = bench::load_bench(&path);
        match (&got, case.get("ok")) {
            (Ok(v), Some(want)) => assert_eq!(text(v), text(want), "bench {name}"),
            (Err(e), None) if case["partial"] == true => {
                assert!(
                    e.starts_with(&format!("--bench {path}: cannot read JSON (")),
                    "bench {name}: {e}"
                );
            }
            (Err(e), None) => assert_eq!(*e, expected_error(case, "{file}", &path), "bench {name}"),
            _ => panic!("bench {name}: {got:?}"),
        }
    }
}

#[test]
fn a_bench_path_that_is_a_folder_fails_with_the_read_error() {
    let dir = temp("bench-dir");
    let err = bench::load_bench(&dir.to_string_lossy()).unwrap_err();
    assert_eq!(
        err,
        format!(
            "--bench {}: cannot read JSON (EISDIR: illegal operation on a directory, read)",
            dir.display()
        )
    );
}
