//! `src/tools/docs-fetch.ts`: the documentation of a resolved target, and a topic resolved against it.

use super::jsv::{read, template, text, truthy};
use gt_core::jsval::{prop, type_error};
use gt_core::s16::{self, U, out, u};
use gt_net::types::{FetchResult, SourceType};
use gt_tools_audit::cat;
use gt_tools_audit::support::entry::Entry;
use gt_tools_audit::support::text::join;
use gt_tools_docs::docs_fetch::{self, Fetched};
use gt_tools_docs::docs_resolve::DocsTarget;
use gt_tools_docs::support::guard::with_notice;
use serde_json::Value;

fn string(v: Option<&Value>) -> Option<String> {
    text(v).map(|u| s16::string(&u))
}

/// `buildFailureText` (`src/tools/docs-fetch.ts:42`) for a target the logic crate cannot hold: a source that is the
/// empty string is still listed and still counts as no GitHub URL.
fn failure_text(target: &Value, has_entry: bool, topic: &str, display: &str) -> Result<U, String> {
    let mut lines = vec![
        cat!("Could not fetch documentation for \"", display, "\"."),
        U::new(),
        u("**Sources attempted:**"),
    ];
    for key in ["docsUrl", "llmsTxtUrl", "llmsFullTxtUrl", "githubUrl"] {
        if let Some(url) = text(prop(target, key)?) {
            lines.push(cat!("- ", url));
        }
    }
    lines.extend([U::new(), u("**What to try next:**")]);
    if !has_entry {
        lines.push(u(
            "- Run gt_resolve_library to verify the library ID is correct",
        ));
    }
    lines.push(u("- Try gt_search with your question as a freeform query"));
    if !truthy(prop(target, "githubUrl")?) {
        lines.push(u(
            "- Provide a direct docs URL as the libraryId (e.g. 'https://docs.example.com')",
        ));
    }
    if !topic.is_empty() {
        lines.push(u("- Try without a topic filter to get the main docs page"));
    }
    with_notice(&join(&lines, "\n"))
}

/// Port of `fetchDocsContent` (`src/tools/docs-fetch.ts:57`).
pub async fn fetch_docs_content(
    target: Value,
    entry: Option<Value>,
    library_id: String,
    topic: String,
    version: Option<String>,
) -> Result<Value, String> {
    // The first read of the original is `target.githubUrl`, so a missing target fails there.
    let github = prop(&target, "githubUrl")?;
    let field = |key: &str| prop(&target, key).map(string);
    let display = s16::string(&template(prop(&target, "displayName")?));
    let logic = DocsTarget {
        docs_url: field("docsUrl")?.unwrap_or_default(),
        llms_txt_url: field("llmsTxtUrl")?,
        llms_full_txt_url: field("llmsFullTxtUrl")?,
        github_url: string(github).filter(|g| !g.is_empty()),
        display_name: display.clone(),
    };
    // shortcut: the entry is leaked for the logic crate's 'static borrow; see the matched items of scan.rs.
    let entry = entry
        .filter(|e| truthy(Some(e)) && !gt_core::js::is_undefined(e))
        .map(|e| Entry::new(Box::leak(Box::new(e))));
    let has_entry = entry.is_some();
    Ok(
        match docs_fetch::fetch_docs_content(&logic, entry, &library_id, &topic, version.as_deref())
            .await?
        {
            Fetched::Docs(found) => serde_json::to_value(found).map_err(|e| e.to_string())?,
            Fetched::Message(message) => {
                let failure = cat!(
                    with_notice(&U::new())?,
                    "Could not fetch documentation for \""
                );
                if message.starts_with(&failure) {
                    out(&failure_text(&target, has_entry, &topic, &display)?)
                } else {
                    out(&message)
                }
            }
        },
    )
}

/// The source type the logic crate sorts by: the `llms` and `github` prefixes decide how a page is searched.
fn source_type(name: &str) -> SourceType {
    let known = format!("\"{name}\"");
    serde_json::from_str(&known).unwrap_or(if name.starts_with("llms") {
        SourceType::LlmsTxt
    } else if name.starts_with("github") {
        SourceType::GithubReadme
    } else {
        SourceType::Direct
    })
}

fn fetch_result_of(value: &Value) -> Result<Option<FetchResult>, String> {
    let Some(content) = string(prop(value, "content")?) else {
        return Ok(None);
    };
    let kind = s16::string(&template(prop(value, "sourceType")?));
    Ok(Some(FetchResult {
        content,
        url: string(prop(value, "url")?).unwrap_or_default(),
        source_type: source_type(&kind),
        content_hash: string(prop(value, "contentHash")?),
        fetched_at: string(prop(value, "fetchedAt")?),
    }))
}

/// A fetch result whose content is not a string: the topic scorer reads it only when the topic has terms.
fn untouched(value: Value, topic: &str) -> Result<Value, String> {
    if s16::trim(&s16::u(topic)).is_empty() {
        return Ok(value);
    }
    let content = read(&value, "content")?;
    if gt_docs::links::score_topic_relevance("", topic)? == 1.0 {
        return Ok(value);
    }
    Err(match content {
        Value::Null => type_error("Cannot read properties of null (reading 'replace')"),
        c if gt_core::js::is_undefined(&c) => {
            type_error("Cannot read properties of undefined (reading 'replace')")
        }
        _ => type_error("content.replace is not a function"),
    })
}

/// Port of `applyTopic` (`src/tools/docs-fetch.ts:103`).
pub async fn apply_topic(
    fetch_result: Value,
    topic: String,
    docs_url: String,
    url_patterns: Option<Vec<String>>,
) -> Result<Value, String> {
    let Some(typed) = fetch_result_of(&fetch_result).ok().flatten() else {
        return untouched(fetch_result, &topic);
    };
    let found =
        docs_fetch::apply_topic(typed.clone(), &topic, &docs_url, url_patterns.as_deref()).await?;
    if found == typed {
        return Ok(fetch_result);
    }
    serde_json::to_value(found).map_err(|e| e.to_string())
}
