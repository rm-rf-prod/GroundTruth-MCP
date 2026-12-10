//! `src/services/intent-router.ts`: maps a plain-text query like "use gt mcp" or "check the docs for next.js routing" to
//! the most appropriate gt_* tool with a high-confidence argument set. Heuristic and deterministic.

use crate::intent::detect::{extract_topic, is_project_level_invocation, residual_topic, strip_noise};
use crate::intent::library_detect::detect_library;
use crate::intent::types::IntentMatch;
use crate::intent::verb_routes::{Top, VerbContext, route_verb};
use crate::util::{js_len, trimmed};
use gt_core::rx::{Rx, escape};
use gt_core::s16::{self, u};
use gt_sources::intent_hints::{url_re, verb_hints};
use serde_json::{Map, Value, json};
use std::sync::LazyLock;

/// A verb phrase and the regex that finds it as a whole word: "vs" must not fire inside "canvas", nor "migration"
/// inside "migrations".
struct VerbHintRe {
    tool: &'static str,
    word: &'static str,
    re: Rx,
}

static VERB_HINT_RES: LazyLock<Vec<VerbHintRe>> = LazyLock::new(|| {
    verb_hints()
        .iter()
        .flat_map(|hint| hint.words.iter().map(move |word| (hint.tool.as_str(), word.as_str())))
        .filter_map(|(tool, word)| {
            let source = format!(r"(?<![\w']){}(?![\w'])", s16::string(&escape(&u(word))));
            // INFALLIBLE: the phrase is escaped, so the pattern compiles; the tests count one regex per phrase.
            Rx::try_new(&source, "").ok().map(|re| VerbHintRe { tool, word, re })
        })
        .collect()
});

fn object(pairs: Vec<(&str, Value)>) -> Map<String, Value> {
    pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

/// `detectIntent`: the best gt_* tool and arguments for a query. Always returns something, falling back to gt_search.
pub fn detect_intent(query: &str, project_path: Option<&str>) -> IntentMatch {
    let raw = trimmed(query);
    let text = strip_noise(&raw);
    let raw_units = u(&raw);

    // 1. URL detection: direct gt_get_docs with the URL as libraryId
    if let Some(m) = url_re().find(&raw_units, 0) {
        let url = s16::string(&raw_units[m.start()..m.end()]);
        let args = object(vec![("libraryId", json!(url))]);
        return IntentMatch::new("gt_get_docs", args, "direct URL detected \u{2014} fetch docs from it".to_string(), 0.95);
    }

    // 2. Verb hints: whole-word matches, longest phrase wins
    let text_units = u(&text);
    let mut verb_hits: Vec<(&str, &str)> = VERB_HINT_RES.iter().filter(|h| h.re.test(&text_units)).map(|h| (h.tool, h.word)).collect();
    verb_hits.sort_by_key(|hit| std::cmp::Reverse(js_len(hit.1)));

    let library = detect_library(&text, &raw);
    let surface: Vec<String> = library.iter().map(|l| l.surface.clone()).collect();
    // An about/for topic that is only the library name ("use gt for react") says nothing.
    let explicit = extract_topic(&text);
    let topic = match &explicit {
        Some(e) if library.is_some() && residual_topic(e, &surface).is_none() => None,
        other => other.clone(),
    };

    // 3. Resolve from verb hits; None means the verb does not apply to this query
    if let Some(&(tool, word)) = verb_hits.first() {
        let phrases: Vec<String> = surface.iter().cloned().chain(verb_hits.iter().map(|h| h.1.to_string())).collect();
        let residual = residual_topic(&raw, &phrases);
        let ctx = VerbContext {
            raw: &raw,
            text: &text,
            library: library.as_ref(),
            topic: topic.as_deref(),
            residual: residual.as_deref(),
            project_path,
        };
        if let Some(routed) = route_verb(&Top { tool, word }, &ctx) {
            return routed;
        }
    }

    // 4. Library mentioned, no applicable verb: best practices is the safest default
    if let Some(lib) = &library {
        let subject = topic.or_else(|| residual_topic(&raw, &surface));
        let mut args = object(vec![("libraryId", json!(lib.id))]);
        if let Some(subject) = subject {
            args.insert("topic".to_string(), json!(subject));
        }
        return IntentMatch::new("gt_best_practices", args, format!("library \"{}\" mentioned, no specific verb", lib.name), 0.85);
    }

    // 5. Empty, "use gt" or project-level: auto-scan
    if is_project_level_invocation(&raw) {
        let args = object(vec![("projectPath", json!(project_path.unwrap_or(".")))]);
        let reason = r#"project-level invocation ("use gt", "scan this project", etc.)"#;
        return IntentMatch::new("gt_auto_scan", args, reason.to_string(), 0.8);
    }

    // 6. Final fallback: freeform search
    let args = object(vec![("query", json!(raw))]);
    IntentMatch::new("gt_search", args, "no specific tool matched \u{2014} defaulting to freeform search".to_string(), 0.55)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn route(query: &str) -> (String, String) {
        let m = detect_intent(query, None);
        (m.tool, serde_json::to_string(&m.args).unwrap_or_default())
    }

    #[test]
    fn every_verb_phrase_has_a_regex() {
        assert_eq!(VERB_HINT_RES.len(), verb_hints().iter().map(|h| h.words.len()).sum::<usize>());
    }

    #[test]
    fn a_url_routes_to_get_docs() {
        let m = detect_intent("  read https://react.dev/learn please ", None);
        assert_eq!((m.tool.as_str(), m.confidence), ("gt_get_docs", 0.95));
        assert_eq!(m.args["libraryId"], "https://react.dev/learn");
    }

    #[test]
    fn project_level_and_fallback_routes() {
        assert_eq!(route("use gt"), ("gt_auto_scan".into(), r#"{"projectPath":"."}"#.into()));
        assert_eq!(detect_intent("use gt", Some("/p")).args["projectPath"], "/p");
        let (tool, args) = route("zzz qqq flurble");
        assert_eq!((tool.as_str(), args.as_str()), ("gt_search", r#"{"query":"zzz qqq flurble"}"#));
    }

    #[test]
    fn a_library_without_a_verb_gets_best_practices() {
        let (tool, args) = route("prisma relations");
        assert_eq!(tool, "gt_best_practices");
        assert!(args.starts_with(r#"{"libraryId":"prisma"#), "{args}");
    }
}
