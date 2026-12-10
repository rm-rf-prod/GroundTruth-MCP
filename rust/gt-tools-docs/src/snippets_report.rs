//! src/tools/snippets-report.ts: renders what gt_snippets found.

use crate::support::guard::with_notice;
use gt_core::s16::{U, out, u};
use gt_net::types::{Snippet, SnippetIndex};
use gt_tools_audit::cat;
use gt_tools_audit::support::text::join;
use serde_json::{Value, json};

/// The text-only answer: `{ content: [{ type: "text", text }] }`.
fn text_only(text: &[u16]) -> Value {
    json!({ "content": [{ "type": "text", "text": out(text) }] })
}

/// `renderNoIndex`: no snippets are indexed for the library.
pub fn render_no_index(display_name: &str) -> Value {
    let lines = [
        format!("No snippets indexed for \"{display_name}\"."),
        String::new(),
        "**What to try next:**".to_owned(),
        "- Run gt_resolve_library to confirm the library ID".to_owned(),
        "- Try gt_examples for real-world usage examples from GitHub repositories".to_owned(),
        "- Try gt_get_docs for prose-style content".to_owned(),
        "- Re-run with refresh:true if the cache may be stale".to_owned(),
    ];
    text_only(&u(&lines.join("\n")))
}

/// The parameters of `renderNoTopicMatch`.
pub struct NoTopicMatch<'a> {
    pub index: &'a SnippetIndex,
    pub display_name: &'a str,
    pub library: &'a str,
    pub topic: &'a str,
    pub version: Option<&'a str>,
    pub language: Option<&'a str>,
}

/// `renderNoTopicMatch`: the topic matched nothing in a non-empty index; say so and show what is available.
pub fn render_no_topic_match(p: &NoTopicMatch) -> Value {
    let (index, topic) = (p.index, p.topic);
    let available: Vec<String> = index
        .snippets
        .iter()
        .take(10)
        .map(|s| {
            let language = if s.language.is_empty() {
                String::new()
            } else {
                format!(" ({})", s.language)
            };
            format!("- {}{language}", s.title)
        })
        .collect();
    let in_language = p
        .language
        .filter(|l| !l.is_empty())
        .map_or(String::new(), |l| format!(" in {l}"));
    let count = index.snippets.len();
    let lines = [
        format!(
            "# {} \u{2014} no snippets match \"{topic}\"{in_language}",
            p.display_name
        ),
        String::new(),
        format!(
            "The snippet index for {} ({count} snippets from {}) contains no code matching that topic. Closest available snippets:",
            p.display_name, index.source_url
        ),
        String::new(),
        available.join("\n"),
        String::new(),
        "**What to try next:**".to_owned(),
        "- Re-run with one of the topics listed above, or without a topic to see everything"
            .to_owned(),
        format!("- Try gt_get_docs with topic \"{topic}\" for prose documentation"),
        "- Try gt_examples for real-world GitHub usage of this pattern".to_owned(),
    ];
    let mut answer = text_only(&u(&lines.join("\n")));
    answer["structuredContent"] = json!({
        "library": p.library,
        "displayName": p.display_name,
        "topic": topic,
        "version": p.version,
        "language": p.language,
        "sourceUrl": index.source_url,
        "totalSnippets": 0,
        "indexedSnippets": count,
        "snippets": [],
    });
    answer
}

/// The parameters of `renderSnippetResult`.
pub struct SnippetResult<'a> {
    pub snippets: &'a [Snippet],
    pub library: &'a str,
    pub display_name: &'a str,
    pub topic: &'a str,
    pub version: Option<&'a str>,
    pub language: Option<&'a str>,
    pub source_url: &'a str,
    pub built_at: &'a str,
    pub from_cache: bool,
}

/// `renderSnippetResult`; the error is a failure the original throws (rendering, the watermark key).
pub fn render_snippet_result(p: &SnippetResult) -> Result<Value, String> {
    let mut header: Vec<U> = vec![cat!("# ", p.display_name, " Snippets")];
    if !p.topic.is_empty() {
        header.push(cat!("> Topic: ", p.topic));
    }
    if let Some(v) = p.version.filter(|v| !v.is_empty()) {
        header.push(cat!("> Version: ", v));
    }
    if let Some(l) = p.language.filter(|l| !l.is_empty()) {
        header.push(cat!("> Language: ", l));
    }
    header.push(cat!("> Source: ", p.source_url));
    header.push(cat!(
        "> Indexed: ",
        p.built_at,
        if p.from_cache { " (cache)" } else { "" }
    ));
    let listing = gt_snippets::port::render_snippets(
        serde_json::to_value(p.snippets).map_err(|e| e.to_string())?,
    )?;
    let text = with_notice(&cat!(join(&header, "\n"), "\n\n---\n\n", listing))?;
    let listed: Vec<Value> = p
        .snippets
        .iter()
        .map(|s| {
            let score = if s.score.fract() == 0.0 { json!(s.score as i64) } else { json!(s.score) };
            json!({ "id": s.id, "title": s.title, "description": s.description, "language": s.language, "code": s.code, "source": s.source, "score": score })
        })
        .collect();
    let mut answer = text_only(&text);
    answer["structuredContent"] = json!({
        "library": p.library,
        "displayName": p.display_name,
        "topic": p.topic,
        "version": p.version,
        "language": p.language,
        "sourceUrl": p.source_url,
        "builtAt": p.built_at,
        "fromCache": p.from_cache,
        "totalSnippets": p.snippets.len(),
        "snippets": listed,
    });
    Ok(answer)
}
