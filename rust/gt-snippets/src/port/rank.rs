//! `rankSnippets`, with the JS behavior on any input value:
//! the recorded cases pass non-arrays and non-object items too.

use super::extract::normalize_language;
use super::jsval::{get, template, text, tokenize, truthy, type_error};
use crate::js;
use gt_core::tokenize::tokenize_str;
use serde_json::{Map, Value};

fn score(s: &Value, query: &[String], idf: &[f64]) -> Result<f64, String> {
    if query.is_empty() {
        return Ok(1.0);
    }
    let title = tokenize(get(s, "title"))?;
    let desc = tokenize(get(s, "description"))?;
    let code = tokenize(get(s, "code"))?;
    let mut score = 0.0;
    for (qt, idf) in query.iter().zip(idf) {
        let w = 1.0 + idf;
        if title.iter().any(|t| t == qt) {
            score += 12.0 * w;
        } else if title.iter().any(|t| t.contains(qt.as_str())) {
            score += 6.0 * w;
        }
        if desc.contains(qt) {
            score += 4.0 * w;
        }
        if code.contains(qt) {
            score += 3.0 * w;
        }
    }
    if score > 0.0 {
        let lang = get(s, "language");
        if truthy(lang) && text(lang).as_deref() != Some("text") {
            score += 1.0;
        }
        if text(get(s, "description")).is_some_and(|d| !d.is_empty()) {
            score += 1.0;
        }
    }
    Ok(score)
}

/// `{...s, score}`: a string spreads its UTF-16 code units, an array its indexes, other
/// primitives nothing.
fn with_score(s: &Value, score: f64) -> Value {
    let mut o = match (js::string_units(s), s) {
        (Some(units), _) => units
            .iter()
            .enumerate()
            .map(|(i, u)| (i.to_string(), js::utf16_string(&[*u])))
            .collect(),
        (None, Value::Object(o)) => o.clone(),
        (None, Value::Array(items)) => items
            .iter()
            .enumerate()
            .map(|(i, v)| (i.to_string(), v.clone()))
            .collect(),
        _ => Map::new(),
    };
    o.insert("score".into(), js::number(score));
    Value::Object(o)
}

/// `arr.slice(0, max)` with JS integer conversion.
fn slice_end(len: usize, max: f64) -> usize {
    if max.is_nan() {
        return 0;
    }
    let m = max.trunc();
    if m < 0.0 {
        (len as f64 + m).max(0.0) as usize
    } else {
        m.min(len as f64) as usize
    }
}

pub fn rank(
    snippets: &Value,
    topic: &str,
    language: Option<&str>,
    max: Option<f64>,
) -> Result<Vec<Value>, String> {
    let lang = language.filter(|l| !l.is_empty());
    let filtered: Vec<&Value> = match (snippets, lang) {
        (Value::Array(a), Some(l)) => {
            let want = normalize_language(l);
            let mut kept = Vec::new();
            for s in a {
                if matches!(s, Value::Null) || js::is_undefined(s) {
                    let what = if matches!(s, Value::Null) {
                        "null"
                    } else {
                        "undefined"
                    };
                    return Err(type_error(&format!(
                        "Cannot read properties of {what} (reading 'language')"
                    )));
                }
                if text(get(s, "language")).as_deref() == Some(want.as_str()) {
                    kept.push(s);
                }
            }
            kept
        }
        (Value::Array(a), None) => a.iter().collect(),
        (Value::Null, Some(_)) => {
            return Err(type_error(
                "Cannot read properties of null (reading 'filter')",
            ));
        }
        (_, Some(_)) => return Err(type_error("snippets.filter is not a function")),
        (Value::Null, None) => {
            return Err(type_error(
                "Cannot read properties of null (reading 'length')",
            ));
        }
        (Value::String(_), None) => return Err(type_error("filtered.map is not a function")),
        (_, None) if !tokenize_str(topic).is_empty() => {
            return Err(type_error("snippets is not iterable"));
        }
        (_, None) => return Err(type_error("filtered.map is not a function")),
    };
    let query = tokenize_str(topic);
    let n = filtered.len().max(1) as f64;
    let mut idf = Vec::with_capacity(query.len());
    for qt in &query {
        let mut df = 0.0;
        for s in &filtered {
            if matches!(s, Value::Null) {
                return Err(type_error(
                    "Cannot read properties of null (reading 'title')",
                ));
            }
            let all = format!(
                "{} {} {}",
                template(get(s, "title")),
                template(get(s, "description")),
                template(get(s, "code"))
            );
            if tokenize_str(&all).iter().any(|t| t.contains(qt.as_str())) {
                df += 1.0;
            }
        }
        // libm's log is fdlibm's, as V8's Math.log; glibc's ln differs in the last bit.
        idf.push(libm::log((n - df + 0.5) / (df + 0.5) + 1.0));
    }
    let mut scored = Vec::with_capacity(filtered.len());
    for s in filtered {
        let sc = score(s, &query, &idf)?;
        if query.is_empty() || sc > 0.0 {
            scored.push((sc, with_score(s, sc)));
        }
    }
    js::sort(&mut scored, |a, b| b.0 - a.0);
    let end = slice_end(scored.len(), max.unwrap_or(10.0));
    Ok(scored.into_iter().take(end).map(|(_, v)| v).collect())
}
