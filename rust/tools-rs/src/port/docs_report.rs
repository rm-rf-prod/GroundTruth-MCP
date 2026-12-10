//! `renderDocs` (`src/tools/docs-report.ts:102`): the page with its evidence footer, or an honest miss. The
//! source type is whatever string the caller passes, and the evidence numbers are JS numbers.

use super::bp::string_for;
use super::evidence::{block, summarize, weak_note};
use super::jsv::{
    destructure, is_zero, member, not_callable, number, read, template, truthy, undef,
};
use gt_core::jsval::prop;
use gt_core::s16::{self, U, out};
use gt_docs::fetcher::is_index_content;
use gt_evidence::port::render::{build_honest_miss, extract_heading_outline};
use gt_tools_audit::cat;
use gt_tools_audit::support::text::join;
use gt_tools_docs::docs_links::topic_links;
use gt_tools_docs::support::guard::with_notice;
use gt_tools_docs::support::pipeline::quality;
use serde_json::{Map, Value, json};

fn passthrough(v: Option<&Value>) -> Value {
    v.cloned().unwrap_or_else(undef)
}

/// `value ?? null`.
fn nullish(v: Option<&Value>) -> Value {
    v.filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null)
}

fn urls(sources: Option<&Value>) -> Result<Vec<Value>, String> {
    match sources {
        Some(Value::Array(list)) => list.iter().map(|s| read(s, "url")).collect(),
        other => Err(not_callable(other, "sourcesTried", "map")),
    }
}

fn response(text: &[u16], structured: Map<String, Value>, resolved: bool) -> Value {
    json!({
        "response": { "content": [{ "type": "text", "text": out(text) }], "structuredContent": structured },
        "resolved": resolved,
    })
}

fn render_miss(input: &Value, barely_mentioned: bool) -> Result<Value, String> {
    let f = |k: &str| prop(input, k);
    let (display_name, topic, fetched) = (f("displayName")?, f("topic")?, f("fetchResult")?);
    let tried = urls(f("sourcesTried")?)?;
    let outline: Vec<Value> = extract_heading_outline(&string_for(f("safe")?, "match")?, 8.0)
        .iter()
        .map(|h| out(h))
        .collect();
    let miss = build_honest_miss(&json!({
        "subject": passthrough(display_name), "topic": passthrough(topic), "tried": tried, "outline": outline,
    }))?;
    let notice = with_notice(&miss)?;
    let mut structured = Map::new();
    for (key, value) in [
        ("libraryId", passthrough(f("libraryId")?)),
        ("displayName", passthrough(display_name)),
        ("topic", passthrough(topic)),
        ("version", nullish(f("version")?)),
        ("sourceUrl", passthrough(member(fetched, "url")?)),
        ("sourceType", passthrough(member(fetched, "sourceType")?)),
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
        ("sourcesTried", Value::Array(urls(f("sourcesTried")?)?)),
        ("content", out(&miss)),
    ] {
        structured.insert(key.to_owned(), value);
    }
    if barely_mentioned {
        structured.insert("weakContent".to_owned(), passthrough(f("text")?));
    }
    Ok(response(&notice, structured, false))
}

/// Port of `renderDocs` (`src/tools/docs-report.ts:102`).
pub fn render_docs(input: Value) -> Result<Value, String> {
    destructure(&input, "libraryId", "input")?;
    let f = |k: &str| prop(&input, k);
    let (display_name, topic, version, body) =
        (f("displayName")?, f("topic")?, f("version")?, f("text")?);
    let (truncated, fetched, evidence, escalated) = (
        f("truncated")?,
        f("fetchResult")?,
        f("evidence")?,
        f("escalated")?,
    );
    let barely = !truthy(member(evidence, "ok")?)
        && number(member(evidence, "occurrences")?) <= 1.0
        && !truthy(member(evidence, "topicInHeading")?)
        && !truthy(member(evidence, "topicInCode")?);
    if truthy(topic) && (is_zero(member(evidence, "matchRatio")?) || barely) {
        return render_miss(&input, barely);
    }
    let topic_text = s16::string(&string_for(topic, "toLowerCase")?);
    let content = string_for(body, "match")?;
    let source_type = member(fetched, "sourceType")?;
    let versions = truthy(version).then(|| vec![s16::string(&template(version))]);
    let (score, hints) = quality(
        &content,
        &topic_text,
        &s16::string(&template(source_type)),
        versions,
    )?;
    let fetched_url = member(fetched, "url")?;
    let is_index = truthy(topic) && is_index_content(&s16::string(&content));
    let links = if is_index {
        topic_links(&content, &topic_text, &s16::string(&template(fetched_url)))?
    } else {
        U::new()
    };
    let page: &[u16] = if links.is_empty() { &content } else { &links };
    let mut header: Vec<U> = vec![
        cat!("# ", template(display_name), " Documentation"),
        cat!(
            "> Source: ",
            template(source_type),
            " \u{2014} ",
            template(fetched_url)
        ),
    ];
    if truthy(topic) {
        header.push(cat!("> Topic: ", template(topic)));
    }
    if !links.is_empty() {
        header.push(cat!("> Note: Only a documentation INDEX was found. These are its links that match your topic \u{2014} fetch them for the answer."));
    }
    if is_index && links.is_empty() {
        header.push(cat!("> Note: This is a documentation INDEX (link list), not the answer itself \u{2014} fetch the linked pages that match your topic."));
    }
    if truthy(truncated) && links.is_empty() {
        header.push(cat!(
            "> Note: More matching sections were truncated; narrow the topic."
        ));
    }
    if truthy(topic) && !truthy(member(evidence, "ok")?) {
        header.push(weak_note(evidence)?);
    }
    if score < 0.4 {
        let why = if hints.is_empty() {
            "try a more specific topic or different library ID.".to_owned()
        } else {
            hints.join("; ")
        };
        header.push(cat!("> Quality: Low \u{2014} ", why));
    }
    let footer = block(
        f("sourcesTried")?,
        topic,
        if truthy(topic) { evidence } else { None },
        escalated,
    )?;
    let text = with_notice(&cat!(join(&header, "\n"), "\n\n---\n\n", page, footer))?;
    let mut structured = Map::new();
    for (key, value) in [
        ("libraryId", passthrough(f("libraryId")?)),
        ("displayName", passthrough(display_name)),
        ("topic", passthrough(topic)),
        ("version", nullish(version)),
        ("sourceUrl", passthrough(fetched_url)),
        ("sourceType", passthrough(source_type)),
        ("contentHash", passthrough(member(fetched, "contentHash")?)),
        ("fetchedAt", passthrough(member(fetched, "fetchedAt")?)),
        ("truncated", passthrough(truncated)),
        ("qualityScore", gt_core::js::number(score)),
        ("qualityHints", json!(hints)),
        ("evidence", summarize(evidence, topic, escalated)?),
        ("content", out(page)),
    ] {
        structured.insert(key.to_owned(), value);
    }
    Ok(response(&text, structured, content.len() > 200))
}
