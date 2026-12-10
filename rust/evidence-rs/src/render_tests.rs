use gt_core::s16::{self, u};
use gt_evidence::port::render::*;
use serde_json::{Value, json};

fn miss(v: &Value) -> Result<String, String> {
    build_honest_miss(v).map(|x| s16::string(&x))
}

#[test]
fn outline_skips_long_and_empty_headings_and_honors_max() {
    let long = "x".repeat(90);
    let text = u(&format!(
        "# One\n## Two\n### {long}\n#### Four\n##### Five\n###   \n"
    ));
    let all = extract_heading_outline(&text, 8.0);
    assert_eq!(all, vec![u("One"), u("Two"), u("Four")]);
    assert_eq!(extract_heading_outline(&text, 2.0).len(), 2);
    assert_eq!(extract_heading_outline(&text, f64::NAN).len(), 0);
    assert_eq!(extract_heading_outline(&text, -1.0).len(), 2);
}

#[test]
fn honest_miss_dedupes_and_uses_default_steps() {
    let out = miss(&json!({"subject": "S", "topic": "t", "tried": ["a", "a", "", "b"]})).unwrap();
    assert!(out.starts_with("# S \u{2014} no topic-specific evidence found\n"));
    assert_eq!(out.matches("\n- a\n").count(), 1);
    assert!(out.contains("combining the library name and \"t\""));
}

#[test]
fn honest_miss_raises_the_errors_js_raises() {
    assert_eq!(
        miss(&Value::Null).unwrap_err(),
        "TypeError: Cannot destructure property 'subject' of 'opts' as it is null."
    );
    assert_eq!(
        miss(&json!({})).unwrap_err(),
        "TypeError: Cannot read properties of undefined (reading 'filter')"
    );
    assert_eq!(
        miss(&json!({"tried": [], "outline": "ab"})).unwrap_err(),
        "TypeError: outline.map is not a function"
    );
    assert_eq!(
        miss(&json!({"tried": [], "nextSteps": 3})).unwrap_err(),
        "TypeError: steps.map is not a function"
    );
}
