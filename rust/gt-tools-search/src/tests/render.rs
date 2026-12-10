use crate::examples_render::{CodeSearch, js, render_code_search, truthy};
use serde_json::{Value, json};

fn item(name: &str, stars: Value, description: Value) -> Value {
    json!({
        "name": name,
        "path": format!("src/{name}"),
        "html_url": format!("https://github.com/o/r/blob/x/src/{name}"),
        "repository": { "full_name": "o/r", "stargazers_count": stars, "description": description },
        "text_matches": [{ "fragment": "first" }, { "fragment": "second" }, { "fragment": "third" }],
    })
}

fn render(
    items: &[Value],
    pattern: Option<&str>,
    language: Option<&str>,
    total: Option<Value>,
) -> Result<(String, Value), String> {
    let search = CodeSearch {
        library: "lib",
        pattern,
        language,
        total_count: total.as_ref(),
        items,
    };
    render_code_search(&search).map(|(text, response)| (gt_core::s16::string(&text), response))
}

#[test]
fn a_hit_prints_its_heading_file_description_and_first_two_fragments() {
    let items = [item("a.ts", json!(12), json!("A  tidy\nlibrary"))];
    let (text, response) = render(&items, Some("hooks"), None, Some(json!(40))).expect("renders");
    assert!(text.contains("# Code Examples: lib \u{2014} hooks\n> Found 40 results, showing top 1\n\n---\n\n## o/r (12 stars)\n> File: [`src/a.ts`](https://github.com/o/r/blob/x/src/a.ts)\n> "), "{text}");
    assert!(
        text.contains("```typescript\nfirst\n```\n\n```typescript\nsecond\n```\n\n---\n"),
        "{text}"
    );
    assert!(!text.contains("third"));
    assert_eq!(
        response["structuredContent"]["results"],
        json!([{ "repo": "o/r", "file": "src/a.ts", "url": "https://github.com/o/r/blob/x/src/a.ts", "stars": 12 }])
    );
    assert_eq!(response["structuredContent"]["pattern"], "hooks");
    assert_eq!(response["structuredContent"]["totalCount"], 40);
}

#[test]
fn the_language_is_python_for_a_py_file_and_the_given_language_wins() {
    let (py, _) = render(
        &[item("a.py", json!(0), Value::Null)],
        None,
        None,
        Some(json!(1)),
    )
    .expect("renders");
    assert!(py.contains("```python\nfirst"), "{py}");
    assert!(!py.contains("stars)"), "{py}");
    let (go, response) = render(
        &[item("a.py", json!(0), Value::Null)],
        None,
        Some("go"),
        Some(json!(1)),
    )
    .expect("renders");
    assert!(go.contains("```go\nfirst"), "{go}");
    assert_eq!(response["structuredContent"]["language"], "go");
    assert!(response["structuredContent"].get("pattern").is_none());
}

#[test]
fn a_missing_total_prints_undefined_and_is_left_out_of_the_answer() {
    let (text, response) = render(&[], None, None, None).expect("renders");
    assert!(
        text.contains("> Found undefined results, showing top 0"),
        "{text}"
    );
    assert!(response["structuredContent"].get("totalCount").is_none());
    assert_eq!(response["structuredContent"]["results"], json!([]));
}

#[test]
fn a_hit_of_the_wrong_shape_is_an_error_the_caller_answers_as_a_failed_search() {
    let no_repository = json!({ "name": "a.ts", "path": "p", "html_url": "u" });
    assert!(render(&[no_repository], None, None, Some(json!(1))).is_err());
    let mut bad_matches = item("a.ts", json!(1), Value::Null);
    bad_matches["text_matches"] = json!("no list");
    assert!(render(&[bad_matches], None, None, Some(json!(1))).is_err());
    let mut bad_fragment = item("a.ts", json!(1), Value::Null);
    bad_fragment["text_matches"] = json!([{ "fragment": 5 }]);
    assert!(render(&[bad_fragment], None, None, Some(json!(1))).is_err());
}

#[test]
fn a_hit_without_its_fields_prints_undefined_and_leaves_the_keys_out() {
    let sparse = json!({ "repository": {}, "text_matches": [] });
    let (text, response) = render(&[sparse], None, None, Some(json!(1))).expect("renders");
    assert!(
        text.contains("## undefined \n> File: [`undefined`](undefined)\n"),
        "{text}"
    );
    assert_eq!(response["structuredContent"]["results"], json!([{}]));
}

#[test]
fn js_text_and_truthiness_follow_javascript() {
    assert_eq!(js(None), "undefined");
    assert_eq!(js(Some(&json!(1.5))), "1.5");
    assert_eq!(js(Some(&json!(null))), "null");
    for (value, expected) in [
        (json!(null), false),
        (json!(""), false),
        (json!(0), false),
        (json!(false), false),
        (json!("a"), true),
        (json!(2), true),
        (json!([]), true),
        (json!({}), true),
    ] {
        assert_eq!(truthy(Some(&value)), expected, "{value}");
    }
    assert!(!truthy(None));
}

#[test]
fn stars_count_as_js_compares_them_with_zero() {
    let heading = |stars: Value| {
        let (text, _) = render(
            &[item("a.ts", stars, Value::Null)],
            None,
            None,
            Some(json!(1)),
        )
        .expect("renders");
        text.lines()
            .find(|l| l.starts_with("## "))
            .unwrap_or_default()
            .to_owned()
    };
    assert_eq!(
        heading(json!({ "$num": "Infinity" })),
        "## o/r (Infinity stars)"
    );
    assert_eq!(heading(json!("7")), "## o/r (7 stars)");
    assert_eq!(heading(json!({ "$num": "-Infinity" })), "## o/r ");
    assert_eq!(heading(json!("x")), "## o/r ");
}
