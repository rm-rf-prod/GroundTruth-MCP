//! `src/utils/evidence/render.ts` over the values a caller passes: the evidence check may carry any numbers
//! (`NaN`, `-0`, fractions), which the typed check of `gt-utils` cannot hold.

use super::jsv::{join_of, length, member, not_callable, number, read, template, text, truthy};
use gt_core::js;
use gt_core::jsval::prop;
use gt_core::s16::U;
use gt_net::logger::iso_now;
use gt_tools_audit::cat;
use gt_tools_audit::support::text::join;
use serde_json::{Value, json};

fn plural(occurrences: Option<&Value>) -> &'static str {
    if occurrences.and_then(js::as_number) == Some(1.0) {
        ""
    } else {
        "s"
    }
}

/// `weakEvidenceNote(check)`.
pub fn weak_note(check: Option<&Value>) -> Result<U, String> {
    let occurrences = member(check, "occurrences")?;
    let missing = member(check, "missingTokens")?;
    let why = if number(occurrences) >= 3.0 && length(missing)?.is_some_and(|n| n > 0.0) {
        cat!(
            "not found in source: ",
            join_of(missing, "check.missingTokens", ", ")?,
            "."
        )
    } else {
        cat!(
            "topic terms appear only sparsely (",
            template(occurrences),
            " occurrence",
            plural(occurrences),
            ")."
        )
    };
    Ok(cat!(
        "> Evidence: Weak \u{2014} ",
        why,
        " Verify against the source before relying on this."
    ))
}

/// `s.fetchedAt.slice(0, 10)`.
fn day(v: Option<&Value>) -> Result<U, String> {
    match v {
        Some(v) => text(Some(v))
            .map(|u| u.into_iter().take(10).collect())
            .ok_or_else(|| not_callable(Some(v), "s.fetchedAt", "slice")),
        None => Err(not_callable(None, "s.fetchedAt", "slice")),
    }
}

fn coverage(check: Option<&Value>, found: Option<f64>, missing: Option<f64>) -> Result<U, String> {
    let total = match (found, missing) {
        (Some(a), Some(b)) => a + b,
        _ => f64::NAN,
    };
    let shown = |n: Option<f64>| template(n.map(js::number).as_ref());
    let occurrences = member(check, "occurrences")?;
    let mut signals: Vec<&str> = Vec::new();
    if truthy(member(check, "topicInHeading")?) {
        signals.push("headings");
    }
    if truthy(member(check, "topicInCode")?) {
        signals.push("code blocks");
    }
    let place = if signals.is_empty() {
        String::new()
    } else {
        format!(", present in {}", signals.join(" + "))
    };
    Ok(cat!(
        "- Topic coverage: ",
        shown(found),
        "/",
        shown(Some(total)),
        " terms, ",
        template(occurrences),
        " occurrence",
        plural(occurrences),
        place
    ))
}

/// `buildEvidenceBlock({ sources, topic, check, escalated })`.
pub fn block(
    sources: Option<&Value>,
    topic: Option<&Value>,
    check: Option<&Value>,
    escalated: Option<&Value>,
) -> Result<U, String> {
    let Some(Value::Array(all)) = sources else {
        return Err(not_callable(sources, "sources", "filter"));
    };
    let mut seen: Vec<U> = Vec::new();
    let mut unique: Vec<&Value> = Vec::new();
    for s in all {
        let url = prop(s, "url")?;
        if !truthy(url) {
            continue;
        }
        let key = template(url);
        if !seen.contains(&key) {
            seen.push(key);
            unique.push(s);
        }
    }
    let mut lines: Vec<U> = ["", "---", "", "## Evidence"]
        .iter()
        .map(|l| cat!(*l))
        .collect();
    lines.push(cat!(
        "- Fetched live ",
        iso_now().chars().take(10).collect::<String>()
    ));
    for s in unique.into_iter().take(8) {
        let mut meta: Vec<U> = Vec::new();
        if truthy(prop(s, "sourceType")?) {
            meta.push(template(prop(s, "sourceType")?));
        }
        if truthy(prop(s, "fetchedAt")?) {
            meta.push(cat!("fetched ", day(prop(s, "fetchedAt")?)?));
        }
        let tail = if meta.is_empty() {
            U::new()
        } else {
            cat!(" (", join(&meta, ", "), ")")
        };
        lines.push(cat!("- Source: ", template(prop(s, "url")?), tail));
    }
    if truthy(topic) && check.is_some_and(|c| truthy(Some(c))) {
        let found = length(member(check, "matchedTokens")?)?;
        let missing_tokens = member(check, "missingTokens")?;
        lines.push(coverage(check, found, length(missing_tokens)?)?);
        if length(missing_tokens)?.is_some_and(|n| n > 0.0) {
            lines.push(cat!(
                "- Terms not found in source: ",
                join_of(missing_tokens, "check.missingTokens", ", ")?
            ));
        }
    }
    if truthy(escalated) {
        lines.push(cat!(
            "- Retrieval: topic-targeted deep fetch (initial page lacked sufficient topic evidence)"
        ));
    }
    Ok(join(&lines, "\n"))
}

/// The `evidence` object of a structured answer.
pub fn summarize(
    evidence: Option<&Value>,
    topic: Option<&Value>,
    escalated: Option<&Value>,
) -> Result<Value, String> {
    let get = |key: &str| -> Result<Value, String> {
        evidence.map_or_else(
            || Err(not_callable(None, "evidence", key)),
            |e| read(e, key),
        )
    };
    let (ok, ratio) = (get("ok")?, member(evidence, "matchRatio")?);
    let verdict = if !truthy(topic) {
        "untargeted"
    } else if truthy(member(evidence, "ok")?) {
        "strong"
    } else if number(ratio) > 0.0 {
        "weak"
    } else {
        "miss"
    };
    Ok(json!({
        "ok": ok,
        "matchRatio": get("matchRatio")?,
        "occurrences": get("occurrences")?,
        "matchedTokens": get("matchedTokens")?,
        "missingTokens": get("missingTokens")?,
        "escalated": escalated.cloned().unwrap_or_else(super::jsv::undef),
        "verdict": verdict,
    }))
}
