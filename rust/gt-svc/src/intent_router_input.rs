//! `detectIntent({ query, projectPath }: IntentInput)` for any value a caller can pass: the destructuring of the
//! parameter and the `query.trim()` that follows fail with the same TypeErrors as the original.

use crate::intent_router::detect_intent;
use serde_json::Value;

fn is_undefined(value: &Value) -> bool {
    value.as_object().is_some_and(|o| o.len() == 1 && o.get("$undefined") == Some(&Value::Bool(true)))
}

/// `input[key]` of a destructured parameter: `None` is `undefined`.
fn member<'a>(input: &'a Value, key: &str) -> Option<&'a Value> {
    input.as_object().and_then(|o| o.get(key)).filter(|v| !is_undefined(v))
}

/// `detectIntent(input)` as the JSON of its `IntentMatch`.
pub fn detect_intent_input(input: &Value) -> Result<Value, String> {
    if is_undefined(input) {
        return Err("TypeError: Cannot destructure property 'query' of 'undefined' as it is undefined.".into());
    }
    if input.is_null() {
        return Err("TypeError: Cannot destructure property 'query' of 'object null' as it is null.".into());
    }
    let query = match member(input, "query") {
        Some(Value::String(query)) => query,
        None => {
            return Err("TypeError: Cannot read properties of undefined (reading 'trim')".into());
        }
        Some(Value::Null) => {
            return Err("TypeError: Cannot read properties of null (reading 'trim')".into());
        }
        Some(_) => return Err("TypeError: query.trim is not a function".into()),
    };
    // `projectPath ?? "."` goes into the arguments as it is: a path that is not a string is put back afterwards.
    let project = member(input, "projectPath").filter(|p| !p.is_null());
    let text = project.and_then(Value::as_str);
    let mut found = detect_intent(query, text).to_value();
    if let Some(other) = project.filter(|p| !p.is_string())
        && let Some(slot) = found.get_mut("args").and_then(|a| a.get_mut("projectPath"))
    {
        *slot = other.clone();
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn tool(input: Value) -> Result<String, String> {
        detect_intent_input(&input).map(|v| v["tool"].as_str().unwrap_or_default().to_string())
    }

    #[test]
    fn a_query_is_routed_and_a_project_path_is_passed_on() {
        assert_eq!(tool(json!({"query": "use gt"})), Ok("gt_auto_scan".into()));
        let scan = detect_intent_input(&json!({"query": "use gt", "projectPath": "/srv/app"})).expect("routed");
        assert_eq!(scan["args"], json!({"projectPath": "/srv/app"}));
        let odd = detect_intent_input(&json!({"query": "use gt", "projectPath": 5})).expect("routed");
        assert_eq!(odd["args"], json!({"projectPath": 5}), "a path that is not a string is kept as it is");
        let nulled = detect_intent_input(&json!({"query": "use gt", "projectPath": null})).expect("routed");
        assert_eq!(nulled["args"], json!({"projectPath": "."}), "null falls back like ??");
        assert_eq!(tool(json!({"query": "https://example.com/docs"})), Ok("gt_get_docs".into()));
    }

    #[test]
    fn what_is_not_an_object_with_a_string_query_throws_the_original_errors() {
        let cases = [
            (json!(null), "Cannot destructure property 'query' of 'object null' as it is null."),
            (json!({"$undefined": true}), "Cannot destructure property 'query' of 'undefined' as it is undefined."),
            (json!(5), "Cannot read properties of undefined (reading 'trim')"),
            (json!("abc"), "Cannot read properties of undefined (reading 'trim')"),
            (json!([1]), "Cannot read properties of undefined (reading 'trim')"),
            (json!({}), "Cannot read properties of undefined (reading 'trim')"),
            (json!({"query": {"$undefined": true}}), "Cannot read properties of undefined (reading 'trim')"),
            (json!({"query": null}), "Cannot read properties of null (reading 'trim')"),
            (json!({"query": 5}), "query.trim is not a function"),
            (json!({"query": []}), "query.trim is not a function"),
        ];
        for (input, reason) in cases {
            assert_eq!(tool(input.clone()), Err(format!("TypeError: {reason}")), "{input}");
        }
    }
}
