//! CLI text helpers against what the original's JS produces.

use gt_server::cli::render::{exit_code, render_result};
use gt_server::cli::text::{collapse_spaces, columns, first_sentence, indent};
use serde_json::{Value, json};

#[test]
fn first_sentence_matches_js_split() {
    let cases: Vec<(String, String)> = serde_json::from_str(include_str!("data/first-sentence.json")).expect("battery parses");
    assert_eq!(cases.len(), 2000);
    let bad: Vec<_> = cases.iter().filter(|(t, want)| first_sentence(t) != *want).take(5).collect();
    assert!(bad.is_empty(), "first mismatches: {bad:?}");
}

#[test]
fn sentence_edges() {
    assert_eq!(first_sentence("Use e.g. a name. Then more."), "Use e.g. a name.");
    assert_eq!(first_sentence("xe.g. one. two"), "xe.g.");
    assert_eq!(first_sentence(""), "");
}

#[test]
fn exit_codes() {
    let err = |t: &str| json!({"content":[{"type":"text","text":t}],"isError":true});
    assert_eq!(exit_code(&json!({"content":[]})), 0);
    assert_eq!(exit_code(&err("Input validation error: bad")), 2);
    assert_eq!(exit_code(&err("Invalid arguments for tool x")), 2);
    assert_eq!(exit_code(&err("Input validation errors")), 1);
    assert_eq!(exit_code(&err("boom")), 1);
}

#[test]
fn result_text_and_json() {
    let r: Value = json!({"content":[{"type":"text","text":"a"},{"type":"image"},{"type":"text","text":"b"}]});
    assert_eq!(render_result(&r, false), "a\n\n[image content omitted; use --json]\n\nb\n");
    assert!(render_result(&r, true).starts_with("{\n  \"content\": [\n"));
}

#[test]
fn layout_helpers() {
    assert_eq!(collapse_spaces("a  b   c d"), "a b c d");
    let rows = vec![vec!["a".to_string(), "bb".to_string(), "c".to_string()], vec!["ddd".to_string(), "e".to_string(), String::new()]];
    assert_eq!(columns(&rows), "a    bb  c\nddd  e");
    assert_eq!(indent("a\nb\n", "  "), "  a\n  b\n  ");
}
