//! `renderBestPractices` (`src/tools/best-practices-report.ts:68`).

use super::evidence::{block, summarize, weak_note};
use super::jsv::{destructure, is_zero, member, read, template, text, truthy, undef};
use gt_core::jsval::{prop, type_error};
use gt_core::s16::{self, U, out};
use gt_evidence::port::render::{build_honest_miss, extract_heading_outline};
use gt_tools_audit::cat;
use gt_tools_audit::support::text::join;
use gt_tools_docs::support::guard::with_notice;
use gt_tools_docs::support::pipeline::quality;
use serde_json::{Map, Value, json};

/// The text-and-structure answer every best-practices render ends in.
fn answer(text: &[u16], structured: Map<String, Value>) -> Value {
    json!({ "content": [{ "type": "text", "text": out(text) }], "structuredContent": structured })
}

fn put(map: &mut Map<String, Value>, pairs: Vec<(&str, Value)>) {
    for (key, value) in pairs {
        map.insert(key.to_owned(), value);
    }
}

fn passthrough(v: Option<&Value>) -> Value {
    v.cloned().unwrap_or_else(undef)
}

/// A string the original calls `method` on.
pub(super) fn string_for(v: Option<&Value>, method: &str) -> Result<U, String> {
    match v {
        Some(v) if text(Some(v)).is_some() => Ok(text(Some(v)).unwrap_or_default()),
        Some(Value::Null) => Err(type_error(&format!(
            "Cannot read properties of null (reading '{method}')"
        ))),
        None => Err(type_error(&format!(
            "Cannot read properties of undefined (reading '{method}')"
        ))),
        Some(_) => Err(type_error(&format!("text.{method} is not a function"))),
    }
}

fn render_miss(input: &Value) -> Result<Value, String> {
    let f = |k: &str| prop(input, k);
    let (display_name, topic, body, source_url) =
        (f("displayName")?, f("topic")?, f("text")?, f("sourceUrl")?);
    let urls: Vec<Value> = match f("sourcesTried")? {
        Some(Value::Array(list)) => list
            .iter()
            .map(|s| read(s, "url"))
            .collect::<Result<_, _>>()?,
        other => return Err(super::jsv::not_callable(other, "sourcesTried", "map")),
    };
    let outline: Vec<Value> = extract_heading_outline(&string_for(body, "match")?, 8.0)
        .iter()
        .map(|h| out(h))
        .collect();
    let miss = build_honest_miss(&json!({
        "subject": out(&cat!(template(display_name), " best practices")),
        "topic": passthrough(topic),
        "tried": urls,
        "outline": outline,
        "nextSteps": [
            "Re-run with a broader or differently-worded topic",
            out(&cat!("Try gt_search with \"", template(display_name), " ", template(topic), "\" as a freeform query")),
            "Try gt_get_docs with the same topic for reference documentation",
        ],
    }))?;
    let mut structured = Map::new();
    put(
        &mut structured,
        vec![
            ("libraryId", passthrough(f("resolvedId")?)),
            ("displayName", passthrough(display_name)),
            ("topic", passthrough(topic)),
            ("sourceUrl", passthrough(source_url)),
            ("truncated", json!(false)),
            ("qualityScore", json!(0)),
            (
                "qualityHints",
                json!(["No topic-specific evidence found in any fetched source"]),
            ),
            (
                "evidence",
                summarize(f("evidence")?, topic, f("escalated")?)?,
            ),
            (
                "sourcesTried",
                Value::Array(urls_again(f("sourcesTried")?)?),
            ),
            ("content", out(&miss)),
        ],
    );
    Ok(answer(&with_notice(&miss)?, structured))
}

fn urls_again(sources: Option<&Value>) -> Result<Vec<Value>, String> {
    match sources {
        Some(Value::Array(list)) => list.iter().map(|s| read(s, "url")).collect(),
        other => Err(super::jsv::not_callable(other, "sourcesTried", "map")),
    }
}

/// Port of `renderBestPractices` (`src/tools/best-practices-report.ts:68`).
pub fn render_best_practices(input: Value) -> Result<Value, String> {
    destructure(&input, "displayName", "input")?;
    let f = |k: &str| prop(&input, k);
    let (display_name, topic, body, source_url) =
        (f("displayName")?, f("topic")?, f("text")?, f("sourceUrl")?);
    let (truncated, source_type, evidence, escalated) = (
        f("truncated")?,
        f("sourceType")?,
        f("evidence")?,
        f("escalated")?,
    );
    if truthy(topic) && is_zero(member(evidence, "matchRatio")?) {
        return render_miss(&input);
    }
    let topic_text = string_for(topic, "toLowerCase")?;
    let content = string_for(body, "match")?;
    let source = s16::string(&template(source_type));
    let (score, hints) = quality(&content, &s16::string(&topic_text), &source, None)?;
    let mut header: Vec<U> = vec![cat!(
        "# ",
        template(display_name),
        " \u{2014} Best Practices"
    )];
    if truthy(topic) {
        header.push(cat!("> Topic: ", template(topic)));
    }
    header.push(cat!("> Source: ", template(source_url)));
    if truthy(truncated) {
        header.push(cat!(
            "> Note: More matching sections were truncated; narrow the topic."
        ));
    }
    if truthy(topic) && !truthy(member(evidence, "ok")?) {
        header.push(weak_note(evidence)?);
    }
    if score < 0.4 {
        let why = if hints.is_empty() {
            "try a more specific topic.".to_owned()
        } else {
            hints.join("; ")
        };
        header.push(cat!("> Quality: Low \u{2014} ", why));
    }
    let check = if truthy(topic) { evidence } else { None };
    let footer = block(f("sourcesTried")?, topic, check, escalated)?;
    let text = with_notice(&cat!(
        join(&header, "\n"),
        "\n\n---\n\n",
        content.as_slice(),
        footer
    ))?;
    let mut structured = Map::new();
    put(
        &mut structured,
        vec![
            ("libraryId", passthrough(f("resolvedId")?)),
            ("displayName", passthrough(display_name)),
            ("topic", passthrough(topic)),
            ("sourceUrl", passthrough(source_url)),
            ("truncated", passthrough(truncated)),
            ("qualityScore", gt_core::js::number(score)),
            ("qualityHints", json!(hints)),
            ("evidence", summarize(evidence, topic, escalated)?),
            ("content", out(&content)),
        ],
    );
    Ok(answer(&text, structured))
}
