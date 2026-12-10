//! The JS value semantics the drawing code leans on, each checked against what node prints.

use gt_images::jsv::{
    self, Props, add, iter, kind, max, min, num, pattern_err, round, same_value_zero, slice, st,
    strict_eq, to_s, undef,
};
use serde_json::{Value, json};

fn set(items: Value) -> Value {
    json!({ "$set": items })
}

#[test]
fn slice_matches_array_and_string_slice() {
    let s = |v: Value, a: f64, b: Option<f64>| slice(&v, "v", a, b).unwrap_or_default();
    assert_eq!(s(json!([1, 2, 3, 4]), 1.0, Some(3.0)), json!([2, 3]));
    assert_eq!(s(json!([1, 2, 3, 4]), -2.0, None), json!([3, 4]));
    assert_eq!(s(json!("hello"), 1.0, Some(-1.0)), json!("ell"));
    assert_eq!(s(json!("hello"), -3.0, None), json!("llo"));
    assert_eq!(s(json!("hello"), 10.0, None), json!(""));
    assert_eq!(s(json!("hello"), f64::NAN, None), json!("hello"));
    assert_eq!(
        slice(&json!(5), "x", 0.0, None),
        Err("TypeError: x.slice is not a function".into())
    );
}

#[test]
fn the_operators_follow_js() {
    let sum = |a: Value, b: Value| to_s(&add(&a, &b));
    assert_eq!(
        [
            sum(json!(1), json!(2)),
            sum(json!("a"), json!(1)),
            sum(json!([1]), json!([2])),
            sum(Value::Null, json!(1)),
            sum(undef(), json!(1)),
            sum(json!(true), json!(true)),
            sum(json!({}), json!(1))
        ],
        ["3", "a1", "12", "1", "NaN", "2", "[object Object]1"]
    );
    assert!(min(0.0, -0.0).is_sign_negative() && min(-0.0, 0.0).is_sign_negative());
    assert!(max(-0.0, 0.0).is_sign_positive() && max(0.0, -0.0).is_sign_positive());
    assert!(min(f64::NAN, 1.0).is_nan() && max(1.0, f64::NAN).is_nan());
    assert_eq!(
        (
            min(2.0, 3.0),
            max(2.0, 3.0),
            round(2.5),
            round(-2.5),
            round(0.49)
        ),
        (2.0, 3.0, 3.0, -2.0, 0.0)
    );
    assert!(
        strict_eq(&json!(1), &json!(1))
            && strict_eq(&json!("a"), &json!("a"))
            && strict_eq(&Value::Null, &Value::Null)
    );
    assert!(
        !strict_eq(&json!({}), &json!({}))
            && !strict_eq(&num(f64::NAN), &num(f64::NAN))
            && !strict_eq(&json!(1), &json!("1"))
    );
    assert!(
        same_value_zero(&num(f64::NAN), &num(f64::NAN)) && same_value_zero(&num(0.0), &num(-0.0))
    );
}

#[test]
fn object_literals_keep_js_key_order() {
    let mut p = Props::default();
    for k in ["b", "2", "a", "1", "b"] {
        p.set(k, json!(k));
    }
    let keys: Vec<String> = p.ordered().into_iter().map(|(k, _)| k).collect();
    assert_eq!(keys, ["1", "2", "b", "a"]);
    let mut q = Props::default();
    q.set("x", json!(1));
    q.spread(&json!("ab"));
    q.spread(&json!(["z"]));
    q.spread(&json!(5));
    q.spread(&json!({ "x": 2, "y": 3 }));
    let pairs: Vec<(String, Value)> = q.ordered();
    assert_eq!(
        pairs,
        [
            ("0".into(), json!("z")),
            ("1".into(), json!("b")),
            ("x".into(), json!(2)),
            ("y".into(), json!(3))
        ]
    );
}

#[test]
fn iteration_and_array_patterns() {
    assert_eq!(
        iter(&json!("a\u{1F600}")),
        Some(vec![json!("a"), json!("\u{1F600}")])
    );
    assert_eq!(iter(&set(json!([1, 2]))), Some(vec![json!(1), json!(2)]));
    assert_eq!(iter(&json!([1])), Some(vec![json!(1)]));
    assert_eq!(iter(&json!(5)), None);
    let tail = " is not iterable (cannot read property Symbol(Symbol.iterator))";
    for (v, head) in [
        (undef(), "undefined"),
        (Value::Null, "object null"),
        (json!(5), "number 5"),
        (json!(true), "boolean true"),
        (json!({}), "object"),
    ] {
        assert_eq!(pattern_err(&v), format!("TypeError: {head}{tail}"));
    }
}

#[test]
fn kinds_and_defaults() {
    assert!(matches!(kind(&json!({ "$set": [1] })), jsv::Kind::Set(_)));
    assert!(matches!(
        kind(&json!({ "$set": [1], "x": 1 })),
        jsv::Kind::Obj(_)
    ));
    assert_eq!(jsv::dflt(&undef(), json!(3)), json!(3));
    assert_eq!(jsv::dflt(&Value::Null, json!(3)), Value::Null);
    assert!(jsv::nullish(&Value::Null) && jsv::nullish(&undef()) && !jsv::nullish(&json!(0)));
    assert_eq!(st("x"), json!("x"));
    assert_eq!(jsv::len16("a\u{1F600}"), 3);
    assert_eq!(jsv::array_index("17"), Some(17));
    assert_eq!(jsv::array_index("017"), None);
    assert_eq!(jsv::array_index("-1"), None);
    assert_eq!(
        jsv::own_entries(&json!(["a"])),
        vec![("0".to_owned(), json!("a"))]
    );
    assert_eq!(jsv::type_error("x"), "TypeError: x");
    assert_eq!(
        jsv::read_err(&Value::Null, "k"),
        "TypeError: Cannot read properties of null (reading 'k')"
    );
}
