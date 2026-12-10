//! evidence/render.ts: the heading outline and the honest-miss text.

use crate::js;
use gt_core::jsval::{slice_end, template, to_number, truthy, type_error};
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use serde_json::Value;
use std::sync::LazyLock;

static HEADING: LazyLock<Rx> = LazyLock::new(|| fixed(r"^#{1,4}\s+.+$", "m"));
static HASHES: LazyLock<Rx> = LazyLock::new(|| fixed(r"^#+\s+", ""));

/// extractHeadingOutline: the first headings of a page, at most `max` of 1 to 89 units.
pub fn extract_heading_outline(content: &[u16], max: f64) -> Vec<U> {
    let all: Vec<U> = HEADING
        .all(content)
        .iter()
        .map(|m| {
            let line = HASHES.replace_first(&content[m.start()..m.end()], |_| Vec::new());
            s16::trim(&line).to_vec()
        })
        .filter(|h| !h.is_empty() && h.len() < 90)
        .collect();
    let end = slice_end(all.len(), max);
    all.into_iter().take(end).collect()
}

/// The value as the array a method is called on, or the error V8 raises for calling it.
fn array<'a>(v: Option<&'a Value>, name: &str, method: &str) -> Result<&'a Vec<Value>, String> {
    match v {
        Some(Value::Array(a)) => Ok(a),
        None => Err(type_error(&format!(
            "Cannot read properties of undefined (reading '{method}')"
        ))),
        Some(Value::Null) => Err(type_error(&format!(
            "Cannot read properties of null (reading '{method}')"
        ))),
        Some(_) => Err(type_error(&format!("{name}.{method} is not a function"))),
    }
}

/// A Set key: SameValueZero for text, numbers and booleans; anything else is only equal to itself.
#[derive(PartialEq, Eq, Hash)]
enum Key {
    Text(U),
    Num(u64),
    Bool(bool),
    Own(usize),
}

fn key(v: &Value, index: usize) -> Key {
    if let Some(units) = js::string_units(v) {
        return Key::Text(units);
    }
    if let Some(n) = js::as_number(v) {
        return Key::Num(if n == 0.0 { 0 } else { n.to_bits() });
    }
    match v {
        Value::Bool(b) => Key::Bool(*b),
        _ => Key::Own(index),
    }
}

fn bullets(items: &[Value], out: &mut Vec<U>) {
    out.extend(items.iter().map(|x| [u("- "), template(Some(x))].concat()));
}

/// buildHonestMiss.
pub fn build_honest_miss(opts: &Value) -> Result<U, String> {
    if opts.is_null() || js::is_undefined(opts) {
        let what = if opts.is_null() { "null" } else { "undefined" };
        return Err(type_error(&format!(
            "Cannot destructure property 'subject' of 'opts' as it is {what}."
        )));
    }
    let get = |k: &str| {
        opts.as_object()
            .and_then(|o| o.get(k))
            .filter(|x| !js::is_undefined(x))
    };
    let mut seen = std::collections::HashSet::new();
    let tried: Vec<Value> = array(get("tried"), "tried", "filter")?
        .iter()
        .enumerate()
        .filter(|(i, t)| truthy(Some(t)) && seen.insert(key(t, *i)))
        .take(10)
        .map(|(_, t)| t.clone())
        .collect();
    let topic = template(get("topic"));
    let mut lines: Vec<U> = vec![
        [u("# "), template(get("subject")), u(" \u{2014} no topic-specific evidence found")].concat(),
        u(""),
        [
            u("The fetched documentation does not cover \""),
            topic.clone(),
            u("\" with verifiable depth. Rather than return generic content, here is exactly what was checked:"),
        ]
        .concat(),
        u(""),
        u("**Sources checked:**"),
    ];
    bullets(&tried, &mut lines);
    if let Some(outline) = get("outline").filter(|o| truthy(Some(o))) {
        let long = match outline {
            Value::Array(a) => !a.is_empty(),
            Value::String(s) => !s.is_empty(),
            Value::Object(o) => o.get("length").is_some_and(|n| to_number(Some(n)) > 0.0),
            _ => false,
        };
        if long {
            let items = array(Some(outline), "outline", "map")?;
            lines.extend([u(""), u("**What the fetched documentation DOES cover:**")]);
            bullets(items, &mut lines);
        }
    }
    let default = [
        u("Re-run with a broader or differently-worded topic"),
        [
            u("Try gt_search with a freeform query combining the library name and \""),
            topic,
            u("\""),
        ]
        .concat(),
        u("Try gt_snippets for code-level examples"),
    ];
    lines.extend([u(""), u("**What to try next:**")]);
    match get("nextSteps").filter(|s| !s.is_null()) {
        None => lines.extend(default.iter().map(|s| [u("- "), s.clone()].concat())),
        Some(steps) => bullets(array(Some(steps), "steps", "map")?, &mut lines),
    }
    Ok(lines.join(&10u16))
}
