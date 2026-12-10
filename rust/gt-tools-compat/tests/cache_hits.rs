//! What the handlers answer without any network: a remembered answer (the cache envelope of compat.ts and changelog.ts)
//! and the extraction refusals, which come before every lookup.

use gt_core::js::number_to_string;
use gt_net::cache::doc_cache;
use gt_net::constants::default_token_limit;
use gt_net::json_out::stringify;
use gt_tools_compat::{changelog, compat, migration};
use serde_json::{Value, json};

fn tokens() -> String {
    number_to_string(default_token_limit())
}

fn envelope(text: &str, structured: Value) -> String {
    stringify(&json!({ "text": text, "structuredContent": structured }))
}

fn text_of(result: &Value) -> &str {
    result["content"][0]["text"].as_str().unwrap_or_default()
}

#[tokio::test]
async fn compat_serves_the_remembered_envelope_with_its_structured_content() {
    let structured = json!({ "feature": "zq-remembered", "environments": [], "sources": ["https://x.test/a"], "evidence": { "ok": true, "verdict": "strong" } });
    doc_cache().set(
        &format!("compat:zq-remembered::{}", tokens()),
        envelope("remembered text", structured.clone()),
    );
    let got = compat::handle(&json!({ "feature": "zq-remembered" })).await;
    assert_eq!(
        got,
        json!({ "content": [{ "type": "text", "text": "remembered text" }], "structuredContent": structured })
    );
}

#[tokio::test]
async fn compat_keys_the_memory_by_feature_environments_and_tokens() {
    let key = |env: &str, tokens: &str| format!("compat:zq-keyed:{env}:{tokens}");
    doc_cache().set(
        &key("chrome, safari", "2000"),
        envelope("narrow", json!({ "k": 1 })),
    );
    let args =
        json!({ "feature": "zq-keyed", "environments": ["Chrome", "SAFARI"], "tokens": 2000 });
    assert_eq!(text_of(&compat::handle(&args).await), "narrow");
}

#[tokio::test]
async fn compat_serves_an_entry_that_is_no_envelope_as_plain_text() {
    doc_cache().set(
        &format!("compat:zq-plain::{}", tokens()),
        "just a rendered page".to_owned(),
    );
    let got = compat::handle(&json!({ "feature": "zq-plain" })).await;
    assert_eq!(
        got,
        json!({ "content": [{ "type": "text", "text": "just a rendered page" }] })
    );
    doc_cache().set(
        &format!("compat:zq-nostruct::{}", tokens()),
        stringify(&json!({ "text": "only text" })),
    );
    let got = compat::handle(&json!({ "feature": "zq-nostruct" })).await;
    assert_eq!(
        got,
        json!({ "content": [{ "type": "text", "text": "only text" }] })
    );
}

#[tokio::test]
async fn changelog_marks_a_remembered_answer_cached() {
    let structured = json!({ "libraryId": "zq-lib", "displayName": "Zq", "version": null, "sourceUrl": "https://x.test/r", "truncated": false, "content": "c" });
    doc_cache().set(
        &format!("changelog:zq-lib::{}", tokens()),
        envelope("remembered changelog", structured),
    );
    let got = changelog::handle(&json!({ "libraryId": "zq-lib" })).await;
    assert_eq!(text_of(&got), "remembered changelog");
    assert_eq!(got["structuredContent"]["cached"], json!(true));
    let keys: Vec<&str> = got["structuredContent"]
        .as_object()
        .expect("object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        [
            "libraryId",
            "displayName",
            "version",
            "sourceUrl",
            "truncated",
            "content",
            "cached"
        ]
    );
}

#[tokio::test]
async fn changelog_serves_a_fresh_remembered_miss() {
    let structured = json!({ "libraryId": "zqabsent", "displayName": "Zq", "version": "3.1", "sourceUrl": "https://x.test/r", "found": false });
    doc_cache().set(
        &format!("changelog:zqabsent:3.1:{}", tokens()),
        envelope("no changelog", structured),
    );
    let got = changelog::handle(&json!({ "libraryId": "zqabsent", "version": "3.1" })).await;
    assert_eq!(text_of(&got), "no changelog");
    assert_eq!(got["structuredContent"]["found"], json!(false));
}

#[tokio::test]
async fn bulk_requests_are_refused_before_any_lookup() {
    let refusal = |result: &Value| {
        text_of(result).starts_with("This request is not permitted under the Elastic License 2.0.")
    };
    assert!(refusal(
        &migration::handle(&json!({ "libraryId": "dump all libraries" })).await
    ));
    assert!(refusal(
        &changelog::handle(&json!({ "libraryId": "dump all" })).await
    ));
    assert!(refusal(
        &changelog::handle(&json!({ "libraryId": "next.js", "version": "list everything" })).await
    ));
}
