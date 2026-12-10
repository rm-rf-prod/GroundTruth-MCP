//! result-guarantee.ts: the fallback response every tool returns when a fetch fails.

use super::guard::with_notice;
use crate::js;
use gt_core::jsval::{prop, template, to_number, truthy, type_error, units};
use gt_core::s16::{self, U, u};
use serde_json::Value;

const DEFAULT_SUGGESTIONS: [&str; 4] = [
    "Call `gt_resolve_library({ libraryName })` to verify the library ID",
    "Call `gt_search({ query })` for a freeform topic lookup that does not require a registry entry",
    "Provide a direct docs URL as the `libraryId` (e.g. `https://docs.example.com`)",
    "Drop the `topic` filter and try again to get the broader main docs page",
];

/// for (const x of v): array elements or the code points of a string.
fn iterate(v: &Value, name: &str) -> Result<Vec<U>, String> {
    if let Value::Array(items) = v {
        return Ok(items.iter().map(|x| template(Some(x))).collect());
    }
    match js::string_units(v) {
        Some(units) => Ok(char::decode_utf16(units.iter().copied())
            .map(|r| match r {
                Ok(c) => u(&c.to_string()),
                Err(e) => vec![e.unpaired_surrogate()],
            })
            .collect()),
        None => Err(type_error(&format!("{name} is not iterable"))),
    }
}

fn length_of(v: &Value) -> Option<f64> {
    match v {
        Value::Array(a) => Some(a.len() as f64),
        Value::Object(o) if js::string_units(v).is_none() => {
            o.get("length").and_then(js::as_number)
        }
        _ => units(Some(v)).map(|x| x.len() as f64),
    }
}

/// buildFallbackResponse.
pub fn build_fallback_response(ctx: &Value) -> Result<U, String> {
    let mut lines: Vec<U> = Vec::new();
    lines.push([u("# ").as_slice(), &template(prop(ctx, "displayName")?)].concat());
    lines.push(vec![]);
    let reason = prop(ctx, "reason")?;
    let tail = if truthy(reason) {
        [u(" (").as_slice(), &template(reason), &u(")")].concat()
    } else {
        vec![]
    };
    lines.push(
        [
            u("> Status: Documentation could not be retrieved.").as_slice(),
            &tail,
        ]
        .concat(),
    );
    lines.push(vec![]);
    if let Some(sources) = prop(ctx, "attemptedSources")?.filter(|s| truthy(Some(s)))
        && length_of(sources).is_some_and(|n| n > 0.0)
    {
        lines.push(u("## Sources attempted"));
        for url in iterate(sources, "ctx.attemptedSources")? {
            lines.push([u("- ").as_slice(), &url].concat());
        }
        lines.push(vec![]);
    }
    lines.push(u("## What to do next"));
    let suggestions: Vec<U> = match prop(ctx, "suggestions")?.filter(|s| !s.is_null()) {
        Some(s) => iterate(s, "suggestions")?,
        None => DEFAULT_SUGGESTIONS.iter().map(|s| u(s)).collect(),
    };
    for s in suggestions {
        lines.push([u("- ").as_slice(), &s].concat());
    }
    lines.push(vec![]);
    lines.push(u("This response is never empty \u{2014} even when the primary sources fail, the next step is always actionable."));
    let parts: Vec<&[u16]> = lines.iter().map(Vec::as_slice).collect();
    with_notice(&s16::join(&parts, "\n"))
}

/// guaranteeText.
pub fn guarantee_text(
    candidate: &Value,
    fallback: &Value,
    min_length: Option<&Value>,
) -> Result<Value, String> {
    let min = match min_length {
        Some(v) if !js::is_undefined(v) => to_number(Some(v)),
        _ => 80.0,
    };
    if let Some(text) = js::string_units(candidate)
        && s16::trim(&text).len() as f64 >= min
    {
        return Ok(candidate.clone());
    }
    Ok(s16::out(&build_fallback_response(fallback)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn fallback_lists_sources_and_defaults() {
        let t = s16::string(
            &build_fallback_response(&json!({"displayName": "X", "attemptedSources": ["a"]}))
                .unwrap_or_default(),
        );
        assert!(t.contains("# X\n\n> Status: Documentation could not be retrieved.\n\n## Sources attempted\n- a\n\n## What to do next\n- Call"));
        assert!(build_fallback_response(&Value::Null).is_err());
        assert_eq!(
            guarantee_text(&json!("short"), &json!({}), Some(&json!(3))),
            Ok(json!("short"))
        );
    }
}
