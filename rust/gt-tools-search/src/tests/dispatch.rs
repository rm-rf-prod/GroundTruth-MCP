use crate::dispatch::{escaped, handle};
use gt_utils::port::path_guard::safeguard_path;
use serde_json::json;

fn text(answer: &serde_json::Value) -> &str {
    answer["content"][0]["text"].as_str().expect("text")
}

#[test]
fn quotes_and_backslashes_get_a_backslash() {
    assert_eq!(escaped(r#"a"b\c d"#), r#"a\"b\\c d"#);
    assert_eq!(escaped("plain é"), "plain é");
}

#[tokio::test]
async fn a_project_level_request_routes_to_auto_scan_with_the_resolved_directory() {
    let answer = handle(&json!({ "query": "use gt" })).await;
    let structured = &answer["structuredContent"];
    assert_eq!(structured["tool"], "gt_auto_scan");
    assert_eq!(structured["confidence"], 0.8);
    // A checkout under a hidden directory is refused by safeguard_path: the router's own value then stays.
    let cwd = std::env::current_dir()
        .expect("cwd")
        .to_string_lossy()
        .into_owned();
    if let Ok(resolved) = safeguard_path(&cwd) {
        assert_eq!(structured["args"]["projectPath"], resolved.as_str());
    }
    let text = text(&answer);
    assert!(
        text.contains("# Dispatch \u{2014} routed to `gt_auto_scan`"),
        "{text}"
    );
    assert!(
        text.contains("> Confidence: **80%**  \u{2022}  Reason: project-level invocation"),
        "{text}"
    );
    assert!(
        text.contains(
            "```json\n{\n  \"tool\": \"gt_auto_scan\",\n  \"args\": {\n    \"projectPath\": "
        ),
        "{text}"
    );
    assert!(text.ends_with("gt_search({ query: \"use gt\" })` \u{2014} it never fails to return *something* useful."), "{text}");
}

#[tokio::test]
async fn a_refused_project_path_stays_as_the_router_wrote_it() {
    let answer = handle(&json!({ "query": "use gt", "projectPath": "/etc" })).await;
    assert_eq!(answer["structuredContent"]["args"]["projectPath"], "/etc");
}

#[tokio::test]
async fn the_fallback_names_the_query_with_its_quotes_escaped() {
    let answer = handle(&json!({ "query": "zzz \"q\" qqq flurble" })).await;
    assert_eq!(answer["structuredContent"]["tool"], "gt_search");
    assert_eq!(answer["structuredContent"]["confidence"], 0.55);
    assert!(text(&answer).contains("gt_search({ query: \"zzz \\\"q\\\" qqq flurble\" })"));
}

#[tokio::test]
async fn a_library_without_a_verb_gets_best_practices_and_its_rationale() {
    let answer = handle(&json!({ "query": "prisma relations" })).await;
    assert_eq!(answer["structuredContent"]["tool"], "gt_best_practices");
    assert!(
        text(&answer).contains("## Why this routing?\nYou named a specific library"),
        "{}",
        text(&answer)
    );
    assert!(answer["structuredContent"]["args"].is_object());
}
