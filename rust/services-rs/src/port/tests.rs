use super::*;
use serde_json::json;

#[test]
fn a_page_without_a_string_content_is_a_type_error() {
    let err = assemble_pages(json!([{"url": "https://a.dev"}])).unwrap_err();
    assert_eq!(
        err,
        "TypeError: Cannot read properties of undefined (reading 'split')"
    );
    let err = assemble_pages(json!([{"content": 5, "url": "u"}])).unwrap_err();
    assert_eq!(err, "TypeError: content.split is not a function");
    let err = assemble_pages(json!([null])).unwrap_err();
    assert_eq!(
        err,
        "TypeError: Cannot read properties of null (reading 'content')"
    );
}

#[test]
fn pages_that_are_not_an_array_have_no_map() {
    for (pages, text) in [
        (json!(true), "pages.map is not a function"),
        (json!({"a": 1}), "pages.map is not a function"),
        (json!("abc"), "pages.map is not a function"),
    ] {
        assert_eq!(
            assemble_pages(pages).unwrap_err(),
            format!("TypeError: {text}")
        );
    }
    assert_eq!(
        assemble_pages(Value::Null).unwrap_err(),
        "TypeError: Cannot read properties of null (reading 'map')"
    );
}

#[test]
fn links_that_are_not_an_array_are_read_like_js_reads_them() {
    let ranked = |links: Value, topic: &str| rank_links_for_topic(links, topic.to_string());
    assert_eq!(
        ranked(json!({"a": {"b": "c"}}), "a").unwrap(),
        Vec::<Value>::new()
    );
    assert_eq!(
        ranked(json!({"length": 0}), "hooks").unwrap(),
        Vec::<Value>::new()
    );
    assert_eq!(ranked(json!(""), "hooks").unwrap(), Vec::<Value>::new());
    assert_eq!(
        ranked(json!({"a": 1}), "hooks").unwrap_err(),
        "TypeError: links.map is not a function"
    );
    assert_eq!(
        ranked(Value::Null, "hooks").unwrap_err(),
        "TypeError: Cannot read properties of null (reading 'length')"
    );
    assert_eq!(ranked(Value::Null, "a").unwrap(), Vec::<Value>::new());
}

#[test]
fn pages_are_assembled_in_order() {
    let pages = json!([
        {"content": "one", "url": "https://a.dev"},
        {"content": "two", "url": "https://b.dev"},
    ]);
    assert_eq!(
        assemble_pages(pages).unwrap(),
        "## Source: https://a.dev\n\none\n\n---\n\n## Source: https://b.dev\n\ntwo"
    );
}

#[test]
fn ranked_links_carry_the_score_after_url_and_text() {
    let links = json!([{"url": "https://a.dev/docs/hooks", "text": "Hooks"}]);
    let ranked = rank_links_for_topic(links, "hooks".to_string()).unwrap();
    let keys: Vec<&String> = ranked[0].as_object().unwrap().keys().collect();
    assert_eq!(keys, ["url", "text", "score"]);
}

#[test]
fn a_baseline_reads_like_the_original() {
    assert_eq!(format_baseline(Value::Null).unwrap(), "");
    assert_eq!(format_baseline(js::undefined()).unwrap(), "");
    assert_eq!(
        format_baseline(json!({"level": "high", "highDate": "2024-01-01"})).unwrap(),
        "Baseline: Widely available since 2024-01-01 (supported across all major browsers)."
    );
    assert_eq!(
        format_baseline(json!({"level": "low", "lowDate": ""})).unwrap(),
        "Baseline: Newly available (recently reached cross-browser support)."
    );
    assert_eq!(
        format_baseline(json!("nope")).unwrap(),
        "Baseline: Limited availability (not yet supported in all major browsers)."
    );
}

#[test]
fn the_garbage_verdict_has_its_two_keys_in_order() {
    let out = is_garbage_content(String::new()).unwrap();
    assert_eq!(
        out.to_string(),
        r#"{"garbage":true,"reason":"empty SPA shell"}"#
    );
}
