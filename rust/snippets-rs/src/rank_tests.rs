use gt_snippets::port::rank::*;
use serde_json::{Value, json};
#[test]
fn spreads_like_js() {
    let r = |v: Value| rank(&v, "", None, None).unwrap();
    assert_eq!(
        r(json!(["\u{1F600}"]))[0],
        json!({"0": {"$utf16": [55357]}, "1": {"$utf16": [56832]}, "score": 1})
    );
    assert_eq!(r(json!([[1, 2]]))[0], json!({"0": 1, "1": 2, "score": 1}));
    assert_eq!(r(json!([5]))[0], json!({"score": 1}));
}

#[test]
fn null_item_with_language_filter_throws() {
    assert_eq!(
        rank(&json!([null]), "x", Some("ts"), None).unwrap_err(),
        "TypeError: Cannot read properties of null (reading 'language')"
    );
}

#[test]
fn arrays_render_like_js_templates() {
    let t = |v: Value| gt_snippets::port::jsval::template(Some(&v));
    assert_eq!(t(json!(["a", null, [1, "b"]])), "a,,1,b");
    assert_eq!(t(json!({"a": 1})), "[object Object]");
}
