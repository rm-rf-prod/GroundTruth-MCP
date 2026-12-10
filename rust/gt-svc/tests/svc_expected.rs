//! The pure routing and matching functions compared with what the original returns on 2719 queries
//! (`tools/gen-svc-expected.mts`, data in `tests/data/svc-expected.json`): detectIntent, detectLibrary, registryMatches
//! and findTopicUrls. Every value and its key order must be the same.

use gt_svc::intent::detect::strip_noise;
use gt_svc::intent::library_detect::{DetectedLibrary, detect_library};
use gt_svc::intent_router::detect_intent;
use gt_svc::search::registry_match::registry_matches;
use gt_svc::search::topic_match::find_topic_urls;
use serde_json::{Value, json};
use std::sync::OnceLock;

static EXPECTED: OnceLock<Value> = OnceLock::new();

fn expected() -> &'static Value {
    EXPECTED.get_or_init(|| {
        let text = include_str!("data/svc-expected.json");
        serde_json::from_str(text).expect("svc-expected.json parses")
    })
}

fn rows(name: &str) -> &'static Vec<Value> {
    expected()[name].as_array().unwrap_or_else(|| panic!("{name} is a list"))
}

fn library_value(found: Option<DetectedLibrary>) -> Value {
    found.map_or(Value::Null, |l| json!({ "id": l.id, "name": l.name, "alias": l.alias, "surface": l.surface }))
}

/// Equal as text: the key order of the original's objects counts.
fn same(got: &Value, want: &Value) -> bool {
    serde_json::to_vec(got).ok() == serde_json::to_vec(want).ok()
}

fn check(name: &str, mut actual: impl FnMut(&Value) -> Value) {
    let mut wrong = Vec::new();
    for row in rows(name) {
        let (got, want) = (
            actual(row),
            &row[match name {
                "intent" | "registry" | "topic" => "r",
                _ => "a",
            }],
        );
        if !same(&got, want) {
            wrong.push(format!("{}: got {got}, want {want}", row["q"]));
        }
    }
    assert!(wrong.is_empty(), "{} of {} differ, first: {:#?}", wrong.len(), rows(name).len(), &wrong[..wrong.len().min(5)]);
}

#[test]
fn detect_intent_equals_the_original() {
    check("intent", |row| {
        let query = row["q"].as_str().expect("query");
        detect_intent(query, row["p"].as_str()).to_value()
    });
}

#[test]
fn detect_library_equals_the_original() {
    check("library", |row| library_value(detect_library(row["q"].as_str().expect("query"), row["q"].as_str().expect("query"))));
    let mut wrong = Vec::new();
    for row in rows("library") {
        let raw = row["q"].as_str().expect("query");
        let got = library_value(detect_library(&strip_noise(raw), raw));
        if !same(&got, &row["b"]) {
            wrong.push(format!("{raw}: got {got}, want {}", row["b"]));
        }
    }
    assert!(wrong.is_empty(), "{} differ, first: {:#?}", wrong.len(), &wrong[..wrong.len().min(5)]);
}

#[test]
fn registry_matches_equals_the_original() {
    check("registry", |row| {
        let found = registry_matches(row["q"].as_str().expect("query"));
        Value::Array(found.into_iter().map(|m| json!({ "id": m.id, "topic": m.topic })).collect())
    });
}

#[test]
fn find_topic_urls_equals_the_original() {
    check("topic", |row| {
        let found = find_topic_urls(row["q"].as_str().expect("query"));
        Value::Array(found.into_iter().map(|t| json!({ "name": t.name, "score": t.score, "urls": t.urls })).collect())
    });
}
