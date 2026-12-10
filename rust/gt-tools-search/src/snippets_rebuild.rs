//! src/tools/snippets.ts: the index rebuild of gt_snippets: index again, merge with the stored index, save, rank.

use crate::support::convert::index_of;
use gt_snippets::port::rank_snippets;
use gt_svc::hosts::Hosts;
use gt_svc::snippet_store::SnippetStore;
use gt_svc::snippets::build_index::{Args, build_index};
use gt_tools_docs::snippets_report::{NoTopicMatch, render_no_index, render_no_topic_match};
use gt_tools_docs::snippets_resolve::SnippetTarget;
use serde_json::Value;
use std::collections::HashMap;

/// The most snippets an index keeps.
const KEPT: usize = 500;

/// The arguments of one call, the zod defaults applied.
pub(crate) struct Call {
    pub(crate) library_id: String,
    pub(crate) topic: String,
    pub(crate) version: Option<String>,
    pub(crate) language: Option<String>,
    pub(crate) max: f64,
    pub(crate) refresh: bool,
    pub(crate) project_path: Option<String>,
}

fn snippet_id(snippet: &Value) -> String {
    snippet
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// `new Map(old.map(s => [s.id, s]))`, then `set` for every new snippet, then `.slice(-500)`: a new snippet replaces
/// the old one with its id in place; the last 500 are kept.
pub(crate) fn merged(old: Vec<Value>, new: Vec<Value>) -> Vec<Value> {
    let mut at: HashMap<String, usize> = HashMap::new();
    let mut all: Vec<Value> = Vec::new();
    for snippet in old.into_iter().chain(new) {
        match at.get(&snippet_id(&snippet)) {
            Some(&k) => all[k] = snippet,
            None => {
                at.insert(snippet_id(&snippet), all.len());
                all.push(snippet);
            }
        }
    }
    let cut = all.len().saturating_sub(KEPT);
    all.split_off(cut)
}

/// What a rebuild came to: a finished answer (nothing indexed, nothing matching) or the ranked snippets.
pub(crate) enum Rebuilt {
    Answer(Value),
    Ranked {
        snippets: Vec<Value>,
        source_url: String,
        built_at: String,
    },
}

/// Index the library again, merge with what the store holds, save, and rank for the topic.
pub(crate) async fn rebuild(
    call: &Call,
    target: &SnippetTarget,
    version: Option<&str>,
    store: &SnippetStore,
) -> Result<Rebuilt, String> {
    let library = target.library.as_str();
    let args = Args {
        library,
        version,
        docs_url: &target.docs_url,
        llms_txt_url: target.llms_txt_url.as_deref(),
        llms_full_txt_url: target.llms_full_txt_url.as_deref(),
        github_url: target.github_url.as_deref(),
        topic: &call.topic,
    };
    let Some(mut index) = build_index(Hosts::live(), &args).await? else {
        return Ok(Rebuilt::Answer(render_no_index(&target.display_name)));
    };
    // Topic-directed traversal indexes different pages per topic: the union accumulates coverage instead of each
    // rebuild wiping the last. A refresh is a clean rebuild: merging would carry deleted upstream snippets forever.
    let existing = if call.refresh {
        None
    } else {
        store.load(library, version).await
    };
    if let Some(old) = existing.filter(|e| !e.snippets.is_empty()) {
        index.snippets = merged(old.snippets, std::mem::take(&mut index.snippets));
    }
    if index.snippets.is_empty() {
        return Ok(Rebuilt::Answer(render_no_index(&target.display_name)));
    }
    store.save(&index).await?;
    let ranked = rank_snippets(
        Value::Array(index.snippets.clone()),
        call.topic.clone(),
        call.language.clone(),
        Some(call.max),
    )?;
    if ranked.is_empty() {
        let typed = index_of(&index)?;
        let miss = NoTopicMatch {
            index: &typed,
            display_name: &target.display_name,
            library,
            topic: &call.topic,
            version,
            language: call.language.as_deref(),
        };
        return Ok(Rebuilt::Answer(render_no_topic_match(&miss)));
    }
    Ok(Rebuilt::Ranked {
        snippets: ranked,
        source_url: index.source_url,
        built_at: index.built_at,
    })
}
