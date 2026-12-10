//! `src/tools/snippets-report.ts`: what gt_snippets found, or why it found nothing. The parameters come from the
//! caller untyped, so they are read as JS reads them.

use super::jsv::{
    destructure, length, member, not_callable, printed, read, template, truthy, undef,
};
use gt_core::jsval::prop;
use gt_core::s16::{U, out};
use gt_tools_audit::cat;
use gt_tools_audit::support::text::join;
use gt_tools_docs::support::guard::with_notice;
use serde_json::{Map, Value, json};

/// `value ?? null`.
fn nullish(v: Option<&Value>) -> Value {
    v.filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null)
}

fn passthrough(v: Option<&Value>) -> Value {
    v.cloned().unwrap_or_else(undef)
}

fn text_only(text: &[u16]) -> Value {
    json!({ "content": [{ "type": "text", "text": out(text) }] })
}

/// Port of `renderNoIndex` (`src/tools/snippets-report.ts:11`).
pub fn render_no_index(display_name: String) -> Result<Value, String> {
    Ok(gt_tools_docs::snippets_report::render_no_index(
        &display_name,
    ))
}

/// Port of `renderNoTopicMatch` (`src/tools/snippets-report.ts:32`).
pub fn render_no_topic_match(params: Value) -> Result<Value, String> {
    destructure(&params, "index", "params")?;
    let field = |key: &str| prop(&params, key);
    let (index, display_name, library) =
        (field("index")?, field("displayName")?, field("library")?);
    let (topic, version, language) = (field("topic")?, field("version")?, field("language")?);
    let snippets = member(index, "snippets")?;
    let Some(Value::Array(all)) = snippets else {
        return Err(not_callable(snippets, "index.snippets", "slice"));
    };
    let mut available = Vec::new();
    for s in all.iter().take(10) {
        let lang = if truthy(prop(s, "language")?) {
            cat!(" (", printed(s, "language")?, ")")
        } else {
            U::new()
        };
        available.push(cat!("- ", printed(s, "title")?, lang));
    }
    let source_url = member(index, "sourceUrl")?;
    let count = length(snippets)?.map_or(0, |n| n as usize);
    let in_language = if truthy(language) {
        cat!(" in ", template(language))
    } else {
        U::new()
    };
    let lines = [
        cat!(
            "# ",
            template(display_name),
            " \u{2014} no snippets match \"",
            template(topic),
            "\"",
            in_language
        ),
        U::new(),
        cat!(
            "The snippet index for ",
            template(display_name),
            " (",
            count,
            " snippets from ",
            template(source_url),
            ") contains no code matching that topic. Closest available snippets:"
        ),
        U::new(),
        join(&available, "\n"),
        U::new(),
        cat!("**What to try next:**"),
        cat!("- Re-run with one of the topics listed above, or without a topic to see everything"),
        cat!(
            "- Try gt_get_docs with topic \"",
            template(topic),
            "\" for prose documentation"
        ),
        cat!("- Try gt_examples for real-world GitHub usage of this pattern"),
    ];
    let mut answer = text_only(&join(&lines, "\n"));
    answer["structuredContent"] = json!({
        "library": passthrough(library),
        "displayName": passthrough(display_name),
        "topic": passthrough(topic),
        "version": nullish(version),
        "language": nullish(language),
        "sourceUrl": passthrough(source_url),
        "totalSnippets": 0,
        "indexedSnippets": count,
        "snippets": [],
    });
    Ok(answer)
}

/// Port of `renderSnippetResult` (`src/tools/snippets-report.ts:76`).
pub fn render_snippet_result(params: Value) -> Result<Value, String> {
    destructure(&params, "snippets", "params")?;
    let field = |key: &str| prop(&params, key);
    let (snippets, library, display_name) =
        (field("snippets")?, field("library")?, field("displayName")?);
    let (topic, version, language) = (field("topic")?, field("version")?, field("language")?);
    let (source_url, built_at, from_cache) =
        (field("sourceUrl")?, field("builtAt")?, field("fromCache")?);
    let mut header: Vec<U> = vec![cat!("# ", template(display_name), " Snippets")];
    if truthy(topic) {
        header.push(cat!("> Topic: ", template(topic)));
    }
    if truthy(version) {
        header.push(cat!("> Version: ", template(version)));
    }
    if truthy(language) {
        header.push(cat!("> Language: ", template(language)));
    }
    header.push(cat!("> Source: ", template(source_url)));
    header.push(cat!(
        "> Indexed: ",
        template(built_at),
        if truthy(from_cache) { " (cache)" } else { "" }
    ));
    length(snippets)?;
    let listing = gt_snippets::port::render_snippets(passthrough(snippets))?;
    let body = with_notice(&cat!(join(&header, "\n"), "\n\n---\n\n", listing))?;
    let Some(Value::Array(list)) = snippets else {
        return Err(not_callable(snippets, "snippets", "map"));
    };
    let mut listed = Vec::new();
    for s in list {
        let mut item = Map::new();
        for key in [
            "id",
            "title",
            "description",
            "language",
            "code",
            "source",
            "score",
        ] {
            item.insert(key.to_owned(), read(s, key)?);
        }
        listed.push(Value::Object(item));
    }
    let mut answer = text_only(&body);
    answer["structuredContent"] = json!({
        "library": passthrough(library),
        "displayName": passthrough(display_name),
        "topic": passthrough(topic),
        "version": nullish(version),
        "language": nullish(language),
        "sourceUrl": passthrough(source_url),
        "builtAt": passthrough(built_at),
        "fromCache": passthrough(from_cache),
        "totalSnippets": list.len(),
        "snippets": listed,
    });
    Ok(answer)
}
