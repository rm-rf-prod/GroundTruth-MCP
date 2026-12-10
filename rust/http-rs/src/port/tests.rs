use super::{docsify_to_raw, full_direct, hash_content, is_blocked_ip};
use gt_core::js;
use serde_json::{Value, json};

fn full(value: Value) -> Value {
    full_direct(Some(value)).expect("no throw")
}

#[test]
fn full_direct_follows_direct_and_not_thin_then_md() {
    assert_eq!(full_direct(None), Ok(Value::Null));
    for falsy in [json!(null), json!(false), json!(0), json!("")] {
        assert_eq!(full(falsy), Value::Null);
    }
    assert_eq!(full(json!({"md": "x", "thin": false})), json!("x"));
    assert_eq!(full(json!({"md": "x"})), json!("x"));
    assert_eq!(full(json!({"md": "x", "thin": true})), Value::Null);
    assert_eq!(full(json!({"md": "x", "thin": 1})), Value::Null);
    assert_eq!(full(json!({"md": "x", "thin": 0})), json!("x"));
    assert_eq!(full(json!({"md": "", "thin": false})), json!(""));
}

#[test]
fn full_direct_returns_what_md_holds_and_undefined_without_one() {
    assert_eq!(full(json!({"md": 5})), json!(5));
    assert_eq!(full(json!({"md": null})), Value::Null);
    assert_eq!(full(json!({"md": 5, "thin": true})), Value::Null);
    for none in [
        json!({}),
        json!([]),
        json!("x"),
        json!(true),
        json!({"a": "b"}),
    ] {
        assert!(js::is_undefined(&full(none)));
    }
}

#[test]
fn the_other_exports_delegate() {
    assert_eq!(
        docsify_to_raw("https://x.dev/#/a".into()),
        Ok(Some("https://x.dev/a.md".into()))
    );
    assert_eq!(docsify_to_raw("https://x.dev/a".into()), Ok(None));
    assert_eq!(hash_content("a".into()), Ok("ca978112ca1bbdca".into()));
    assert_eq!(is_blocked_ip("10.0.0.1".into()), Ok(true));
    assert_eq!(is_blocked_ip("8.8.8.8".into()), Ok(false));
}
