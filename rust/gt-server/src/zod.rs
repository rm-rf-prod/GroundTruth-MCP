//! The zod 4 behavior of the 14 tool schemas: parse the arguments against the tool's JSON Schema (as the
//! original captured it) and word the failures like zod does. Output keeps schema order, applies defaults and
//! drops unknown keys. Proven against the original by tests/data/validation.json.

use serde_json::{Map, Value};

mod issues;
#[cfg(test)]
mod tests;

use issues::{Issues, Seg};

pub use issues::received;

const MAX_SAFE: f64 = 9_007_199_254_740_991.0;

/// zod 4 counts code points, not UTF-16 units (a 100-emoji string passes max(200)).
fn string_len(s: &str) -> usize {
    s.chars().count()
}

/// min/max on a value that has a length; zod words them by the value's own kind, even after a type failure.
fn length_checks(spec: &Value, v: &Value, path: &[Seg], issues: &mut Issues) {
    let (len, noun, unit) = match v {
        Value::String(s) => (string_len(s), "string", "characters"),
        Value::Array(a) => (a.len(), "array", "items"),
        _ => return,
    };
    let bound = |a: &str, b: &str| spec.get(a).or_else(|| spec.get(b)).and_then(Value::as_u64);
    if let Some(min) = bound("minLength", "minItems").filter(|m| (len as u64) < *m) {
        issues.add(path, format!("Too small: expected {noun} to have >={min} {unit}"));
    }
    if let Some(max) = bound("maxLength", "maxItems").filter(|m| (len as u64) > *m) {
        issues.add(path, format!("Too big: expected {noun} to have <={max} {unit}"));
    }
}

fn enum_issue(options: &[Value]) -> String {
    let quoted: Vec<String> = options.iter().map(|o| o.to_string()).collect();
    format!("Invalid option: expected one of {}", quoted.join("|"))
}

fn number(spec: &Value, v: Option<&Value>, path: &[Seg], issues: &mut Issues) -> Option<Value> {
    let Some(n) = v.and_then(Value::as_f64).filter(|_| matches!(v, Some(Value::Number(_)))) else {
        issues.add(path, format!("Invalid input: expected number, received {}", received(v)));
        return None;
    };
    let integer = spec["type"] == "integer";
    if integer && n.fract() != 0.0 {
        issues.add(path, "Invalid input: expected int, received number".into());
        return None;
    }
    let before = issues.0.len();
    if integer && n > MAX_SAFE {
        issues.add(path, format!("Too big: expected int to be <={MAX_SAFE}"));
    }
    if integer && n < -MAX_SAFE {
        issues.add(path, format!("Too small: expected int to be >=-{MAX_SAFE}"));
    }
    if let Some(min) = spec.get("minimum").and_then(Value::as_f64).filter(|m| n < *m) {
        issues.add(path, format!("Too small: expected number to be >={min}"));
    }
    if let Some(max) = spec.get("maximum").and_then(Value::as_f64).filter(|m| n > *m) {
        issues.add(path, format!("Too big: expected number to be <={max}"));
    }
    (issues.0.len() == before).then(|| v.cloned()).flatten()
}

fn parse_value(spec: &Value, v: Option<&Value>, path: &mut Vec<Seg>, issues: &mut Issues) -> Option<Value> {
    if let Some(options) = spec.get("enum").and_then(Value::as_array) {
        return match v {
            Some(x) if options.contains(x) => Some(x.clone()),
            _ => {
                issues.add(path, enum_issue(options));
                None
            }
        };
    }
    match spec["type"].as_str() {
        Some("string") => {
            let before = issues.0.len();
            match v {
                Some(Value::String(_)) => {}
                _ => issues.add(path, format!("Invalid input: expected string, received {}", received(v))),
            }
            if let Some(x) = v {
                length_checks(spec, x, path, issues);
            }
            (issues.0.len() == before).then(|| v.cloned()).flatten()
        }
        Some("integer" | "number") => number(spec, v, path, issues),
        Some("boolean") => match v {
            Some(Value::Bool(_)) => v.cloned(),
            _ => {
                issues.add(path, format!("Invalid input: expected boolean, received {}", received(v)));
                None
            }
        },
        Some("array") => parse_array(spec, v, path, issues),
        Some("object") => parse_object(spec, v, path, issues),
        _ => v.cloned(),
    }
}

fn parse_array(spec: &Value, v: Option<&Value>, path: &mut Vec<Seg>, issues: &mut Issues) -> Option<Value> {
    let before = issues.0.len();
    let mut out = Vec::new();
    if let Some(Value::Array(items)) = v {
        let item_spec = &spec["items"];
        for (i, item) in items.iter().enumerate() {
            path.push(Seg::Index(i));
            out.extend(parse_value(item_spec, Some(item), path, issues));
            path.pop();
        }
    } else {
        issues.add(path, format!("Invalid input: expected array, received {}", received(v)));
    }
    if let Some(x) = v {
        length_checks(spec, x, path, issues);
    }
    (issues.0.len() == before).then(|| Value::Array(out))
}

fn parse_object(spec: &Value, v: Option<&Value>, path: &mut Vec<Seg>, issues: &mut Issues) -> Option<Value> {
    let Some(Value::Object(input)) = v else {
        issues.add(path, format!("Invalid input: expected object, received {}", received(v)));
        return None;
    };
    let before = issues.0.len();
    let mut out = Map::new();
    let empty = Map::new();
    let props = spec.get("properties").and_then(Value::as_object).unwrap_or(&empty);
    for (key, prop) in props {
        path.push(Seg::Key(key.clone()));
        match input.get(key) {
            Some(x) => out.extend(parse_value(prop, Some(x), path, issues).map(|p| (key.clone(), p))),
            None => match prop.get("default") {
                Some(d) => {
                    out.insert(key.clone(), d.clone());
                }
                None => {
                    let required = spec["required"].as_array().is_some_and(|r| r.iter().any(|k| k == key.as_str()));
                    if required {
                        parse_value(prop, None, path, issues);
                    }
                }
            },
        }
        path.pop();
    }
    (issues.0.len() == before).then(|| Value::Object(out))
}

/// `Ok` with the parsed arguments, or the joined issue text the SDK puts after "Invalid arguments for tool X: ".
pub fn parse_args(schema: &Value, args: &Value) -> Result<Value, String> {
    let mut issues = Issues(Vec::new());
    let parsed = parse_object(schema, Some(args), &mut Vec::new(), &mut issues);
    match parsed {
        Some(v) => Ok(v),
        None => Err(issues.join()),
    }
}
