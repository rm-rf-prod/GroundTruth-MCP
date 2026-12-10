//! The JS value semantics the drawing code leans on, each checked against what node prints.

use gt_images::jsv::{self, get, method, num, to_n, to_s, truthy, undef};
use serde_json::{Value, json};

fn set(items: Value) -> Value {
    json!({ "$set": items })
}

#[test]
fn values_print_as_strings_do() {
    assert_eq!(to_s(&json!([1, [2, 3], null])), "1,2,3,");
    assert_eq!(to_s(&num(-0.0)), "0");
    assert_eq!(to_s(&num(1e21)), "1e+21");
    assert_eq!(to_s(&undef()), "undefined");
    assert_eq!(to_s(&Value::Null), "null");
    assert_eq!(to_s(&json!(true)), "true");
    assert_eq!(to_s(&json!({ "a": 1 })), "[object Object]");
    assert_eq!(to_s(&set(json!([1]))), "[object Set]");
    assert_eq!(to_s(&json!({ "$utf16": [104, 105] })), "hi");
}

#[test]
fn values_turn_into_numbers_as_number_does() {
    let n = |v: Value| to_n(&v);
    assert_eq!(
        [
            n(json!("")),
            n(json!(" 12 ")),
            n(json!("0x10")),
            n(Value::Null),
            n(json!(true)),
            n(json!([])),
            n(json!(["5"]))
        ],
        [0.0, 12.0, 16.0, 0.0, 1.0, 0.0, 5.0]
    );
    assert!(
        n(json!("abc")).is_nan()
            && n(json!([1, 2])).is_nan()
            && n(json!({})).is_nan()
            && n(undef()).is_nan()
            && n(set(json!([]))).is_nan()
    );
}

#[test]
fn truthiness_follows_js() {
    for falsy in [
        json!(""),
        json!(0),
        num(-0.0),
        num(f64::NAN),
        Value::Null,
        undef(),
        json!(false),
    ] {
        assert!(!truthy(&falsy), "{falsy}");
    }
    for truthy_value in [
        json!("0"),
        json!(" "),
        json!([]),
        json!({}),
        json!(1),
        set(json!([])),
    ] {
        assert!(truthy(&truthy_value), "{truthy_value}");
    }
}

#[test]
fn reads_follow_js_including_the_errors() {
    assert_eq!(
        get(&Value::Null, "a"),
        Err("TypeError: Cannot read properties of null (reading 'a')".into())
    );
    assert_eq!(
        get(&undef(), "b"),
        Err("TypeError: Cannot read properties of undefined (reading 'b')".into())
    );
    assert_eq!(get(&json!("\u{1F600}"), "length"), Ok(json!(2)));
    assert_eq!(get(&json!("abc"), "1"), Ok(json!("b")));
    assert!(jsv::is_undef(&get(&json!("abc"), "01").unwrap_or_default()));
    assert_eq!(get(&json!([7, 8]), "length"), Ok(json!(2)));
    assert_eq!(get(&json!([7, 8]), "1"), Ok(json!(8)));
    assert_eq!(get(&set(json!([1, 2, 3])), "size"), Ok(json!(3)));
    assert!(jsv::is_undef(
        &get(&json!({ "a": 1 }), "b").unwrap_or_default()
    ));
    assert!(jsv::is_undef(&get(&json!(5), "x").unwrap_or_default()));
    assert_eq!(
        to_s(&get(&json!([]), "fill").unwrap_or_default()),
        "function fill() { [native code] }"
    );
    assert_eq!(
        to_s(&get(&json!("x"), "anchor").unwrap_or_default()),
        "function anchor() { [native code] }"
    );
    assert_eq!(jsv::at(&json!(["a", "b"]), 1.0), Ok(json!("b")));
}

#[test]
fn method_lookups_name_the_missing_function() {
    assert_eq!(method(&json!("x"), "label", "split"), Ok(()));
    assert_eq!(method(&json!([]), "metrics", "flatMap"), Ok(()));
    assert_eq!(
        method(&json!(5), "m.unit", "toLowerCase"),
        Err("TypeError: m.unit.toLowerCase is not a function".into())
    );
    assert_eq!(
        method(&json!({}), "o", "slice"),
        Err("TypeError: o.slice is not a function".into())
    );
    assert_eq!(
        method(&Value::Null, "o", "slice"),
        Err("TypeError: Cannot read properties of null (reading 'slice')".into())
    );
}
