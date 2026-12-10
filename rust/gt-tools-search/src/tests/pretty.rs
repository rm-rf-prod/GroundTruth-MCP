use crate::support::pretty::pretty;
use serde_json::json;

#[test]
fn prints_what_json_stringify_prints_with_two_spaces() {
    let value = json!({"tool":"x","args":{"a":["b",1,{},[]],"e":[],"o":{},"s":"q\"\\\n\u{1}é","n":-0.5,"t":true,"z":null}});
    assert_eq!(
        pretty(&value),
        "{\n  \"tool\": \"x\",\n  \"args\": {\n    \"a\": [\n      \"b\",\n      1,\n      {},\n      []\n    ],\n    \"e\": [],\n    \"o\": {},\n    \"s\": \"q\\\"\\\\\\n\\u0001é\",\n    \"n\": -0.5,\n    \"t\": true,\n    \"z\": null\n  }\n}"
    );
}

#[test]
fn whole_numbers_print_without_a_fraction() {
    assert_eq!(pretty(&json!([1.0, 2, 0.1])), "[\n  1,\n  2,\n  0.1\n]");
}
