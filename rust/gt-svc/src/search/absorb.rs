//! `absorb` of `src/services/search/fetch-topic.ts`, once for typed sources and once for any value a caller can pass,
//! with the original's JavaScript behaviour (what it iterates, what it compares, which errors it throws).

use serde_json::Value;

/// `for (const source of fetched) { if (results.some(same)) continue; results.push(source); if (results.length >= limit) break; }`
/// `same` may fail like the callback of `some`; it is only asked while `results` is not empty.
pub fn absorb_by<T>(
    fetched: impl IntoIterator<Item = T>,
    results: &mut Vec<T>,
    limit: f64,
    same: impl Fn(&T, &T) -> Result<bool, String>,
) -> Result<(), String> {
    for source in fetched {
        let mut known = false;
        for existing in results.iter() {
            if same(existing, &source)? {
                known = true;
                break;
            }
        }
        if known {
            continue;
        }
        results.push(source);
        if results.len() as f64 >= limit {
            break;
        }
    }
    Ok(())
}

fn is_undefined(value: &Value) -> bool {
    value.as_object().is_some_and(|o| o.len() == 1 && o.get("$undefined") == Some(&Value::Bool(true)))
}

/// `value.url`: `None` is `undefined`; null and undefined throw like the original.
fn url_of(value: &Value) -> Result<Option<&Value>, String> {
    if value.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'url')".into());
    }
    if is_undefined(value) {
        return Err("TypeError: Cannot read properties of undefined (reading 'url')".into());
    }
    Ok(value.as_object().and_then(|o| o.get("url")).filter(|v| !is_undefined(v)))
}

/// A JS number or string the bridge marks, as the text that decides `===`.
fn marked<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    value.as_object().filter(|o| o.len() == 1).and_then(|o| o.get(key))
}

/// `a === b` for what a JSON value can hold: objects and arrays are different references.
fn strictly_equal(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => match (a, b) {
            (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
            (Value::Object(_), Value::Object(_)) => {
                if let (Some(x), Some(y)) = (marked(a, "$utf16"), marked(b, "$utf16")) {
                    return x == y;
                }
                matches!((marked(a, "$num"), marked(b, "$num")), (Some(x), Some(y)) if x == y && x != "NaN")
            }
            (a, b) => !a.is_object() && !a.is_array() && a == b,
        },
        _ => false,
    }
}

/// `absorb(fetched, results, limit)` for any `fetched`, `results` and `limit`: strings are iterated by character, anything
/// else that is not an array fails like `for...of`, and `results` is only touched once there is something to add.
pub fn absorb_js(fetched: &Value, results: &mut Value, limit: f64) -> Result<(), String> {
    let items: Vec<Value> = match fetched {
        Value::Array(items) => items.clone(),
        Value::String(text) => text.chars().map(|c| Value::String(c.to_string())).collect(),
        _ => return Err("TypeError: fetched is not iterable".into()),
    };
    if items.is_empty() {
        return Ok(());
    }
    let Value::Array(held) = results else {
        let reason = if results.is_null() {
            "Cannot read properties of null (reading 'some')"
        } else if is_undefined(results) {
            "Cannot read properties of undefined (reading 'some')"
        } else {
            "results.some is not a function"
        };
        return Err(format!("TypeError: {reason}"));
    };
    absorb_by(items, held, limit, |existing, source| Ok(strictly_equal(url_of(existing)?, url_of(source)?)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn src(url: &str) -> Value {
        json!({"source": "s", "url": url, "content": "c"})
    }

    #[test]
    fn stops_at_the_limit_and_skips_known_urls() {
        let mut results = json!([src("a")]);
        absorb_js(&json!([src("b"), src("a"), src("c"), src("d")]), &mut results, 3.0).expect("absorbed");
        assert_eq!(results, json!([src("a"), src("b"), src("c")]));
    }

    #[test]
    fn a_limit_that_is_not_reached_takes_everything() {
        for limit in [f64::NAN, f64::INFINITY] {
            let mut results = json!([]);
            absorb_js(&json!([src("a"), src("b")]), &mut results, limit).expect("absorbed");
            assert_eq!(results.as_array().map(Vec::len), Some(2), "{limit}");
        }
        let mut results = json!([]);
        absorb_js(&json!([src("a"), src("b")]), &mut results, -f64::INFINITY).expect("absorbed");
        assert_eq!(results.as_array().map(Vec::len), Some(1), "the first push already meets a limit below it");
    }

    #[test]
    fn what_cannot_be_iterated_or_searched_throws_like_the_original() {
        let mut results = json!([]);
        assert_eq!(absorb_js(&json!(5), &mut results, 1.0), Err("TypeError: fetched is not iterable".into()));
        assert_eq!(absorb_js(&json!({"a": 1}), &mut results, 1.0), Err("TypeError: fetched is not iterable".into()));
        for (bad, reason) in [
            (json!(true), "results.some is not a function"),
            (json!("x"), "results.some is not a function"),
            (Value::Null, "Cannot read properties of null (reading 'some')"),
        ] {
            let mut bad = bad;
            assert_eq!(absorb_js(&json!([src("a")]), &mut bad, 1.0), Err(format!("TypeError: {reason}")));
        }
        let mut untouched = json!(true);
        assert_eq!(absorb_js(&json!([]), &mut untouched, 1.0), Ok(()), "nothing to add, results is never read");
    }

    #[test]
    fn a_string_is_taken_character_by_character_and_primitives_have_no_url() {
        let mut results = json!([src("a")]);
        absorb_js(&json!("xy"), &mut results, 9.0).expect("absorbed");
        assert_eq!(results, json!([src("a"), "x"]), "a second string has no url either: it is known");
        let mut with_null = json!([Value::Null]);
        assert_eq!(
            absorb_js(&json!([src("a")]), &mut with_null, 9.0),
            Err("TypeError: Cannot read properties of null (reading 'url')".into())
        );
        let mut urlless = json!([{"source": "s"}]);
        absorb_js(&json!([1, 2]), &mut urlless, 9.0).expect("absorbed");
        assert_eq!(urlless, json!([{"source": "s"}]), "undefined === undefined: both are known");
    }
}
