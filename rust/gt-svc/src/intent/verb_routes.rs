//! `src/services/intent/verb-routes.ts`: maps the highest-precision verb hit to a concrete tool call. Every branch whose
//! target tool has a required identifier falls back to gt_search when that identifier could not be parsed. `None` means
//! the verb does not apply (compare sides are not libraries, a migration without a version).

use super::detect::extract_migration_versions;
use super::library_detect::DetectedLibrary;
use super::types::IntentMatch;
use super::verb_parse::{batch_names, changelog_version, compare_sides, compat_feature, first_word, mentions_version};
use serde_json::{Map, Value, json};

/// `VerbContext`.
pub struct VerbContext<'a> {
    /// Original, un-normalised query: version ranges and casing survive here.
    pub raw: &'a str,
    /// Noise-stripped, lowercased query used for token matching.
    pub text: &'a str,
    pub library: Option<&'a DetectedLibrary>,
    /// Explicit about/for topic, if the query has one.
    pub topic: Option<&'a str>,
    /// Query minus library name, hint phrases and filler: the subject otherwise.
    pub residual: Option<&'a str>,
    pub project_path: Option<&'a str>,
}

/// The verb hit that decides the route: the tool and the phrase that signalled it.
pub struct Top<'a> {
    pub tool: &'a str,
    pub word: &'a str,
}

type Args = Map<String, Value>;

fn found(tool: &str, args: Args, reason: String, confidence: f64) -> Option<IntentMatch> {
    Some(IntentMatch::new(tool, args, reason, confidence))
}

fn put(args: &mut Args, key: &str, value: impl Into<Value>) {
    args.insert(key.to_string(), value.into());
}

/// `if (subject)`: a non-empty subject.
fn put_subject(args: &mut Args, key: &str, subject: Option<&str>) {
    if let Some(s) = subject.filter(|s| !s.is_empty()) {
        put(args, key, s);
    }
}

fn search_fallback(verb: &str, top: &Top, raw: &str) -> Option<IntentMatch> {
    let args = json!({ "query": raw });
    let reason = format!("{verb} verb detected (\"{}\") but required arguments not parseable \u{2014} fallback to search", top.word);
    found("gt_search", args.as_object().cloned().unwrap_or_default(), reason, 0.5)
}

/// `routeVerb`.
pub fn route_verb(top: &Top, ctx: &VerbContext) -> Option<IntentMatch> {
    let VerbContext { raw, text, library, topic, .. } = *ctx;
    let subject = topic.or(ctx.residual);
    let project = ctx.project_path.unwrap_or(".");
    let word = top.word;
    let mut args = Args::new();
    match top.tool {
        "gt_audit" => {
            put(&mut args, "projectPath", project);
            put(&mut args, "categories", json!(["all"]));
            found("gt_audit", args, format!("detected audit/scan verb (\"{word}\")"), 0.9)
        }
        "gt_migration" => {
            let Some(lib) = library else {
                return search_fallback("migration", top, raw);
            };
            let (from, to) = extract_migration_versions(raw);
            if from.is_none() && !mentions_version(raw) {
                return None;
            }
            put(&mut args, "libraryId", lib.id.as_str());
            if let Some(from) = from {
                put(&mut args, "fromVersion", from);
            }
            if let Some(to) = to {
                put(&mut args, "toVersion", to);
            }
            found("gt_migration", args, format!("detected migration verb (\"{word}\") for {}", lib.name), 0.92)
        }
        "gt_changelog" => {
            let Some(lib) = library else {
                return search_fallback("changelog/release", top, raw);
            };
            put(&mut args, "libraryId", lib.id.as_str());
            if let Some(version) = changelog_version(raw, &lib.surface) {
                put(&mut args, "version", version);
            }
            found("gt_changelog", args, format!("detected changelog/release verb (\"{word}\") for {}", lib.name), 0.92)
        }
        "gt_compare" => {
            let Some(sides) = compare_sides(raw) else {
                return if library.is_some() { None } else { search_fallback("compare", top, raw) };
            };
            put(&mut args, "libraries", json!(sides));
            found("gt_compare", args, format!("detected compare verb (\"{word}\")"), 0.92)
        }
        "gt_compat" => {
            let feature = match topic.filter(|t| !t.is_empty()) {
                Some(t) => t.to_string(),
                None if !text.is_empty() => compat_feature(text),
                None => String::new(),
            };
            if feature.is_empty() {
                return search_fallback("compatibility", top, raw);
            }
            put(&mut args, "feature", feature);
            found("gt_compat", args, format!("detected compatibility verb (\"{word}\")"), 0.85)
        }
        "gt_examples" => {
            let Some(lib) = library else {
                return search_fallback("example", top, raw);
            };
            put(&mut args, "library", lib.alias.as_str());
            put_subject(&mut args, "pattern", subject);
            found("gt_examples", args, format!("detected example verb (\"{word}\") for {}", lib.name), 0.9)
        }
        "gt_best_practices" => {
            let Some(lib) = library else {
                return search_fallback("best-practices", top, raw);
            };
            put(&mut args, "libraryId", lib.id.as_str());
            put_subject(&mut args, "topic", subject);
            found("gt_best_practices", args, format!("detected best-practices verb for {}", lib.name), 0.93)
        }
        "gt_auto_scan" => {
            put(&mut args, "projectPath", project);
            found("gt_auto_scan", args, format!("detected project-scan intent (\"{word}\")"), 0.92)
        }
        "gt_get_docs" => {
            let Some(lib) = library else {
                return search_fallback("docs", top, raw);
            };
            put(&mut args, "libraryId", lib.id.as_str());
            put_subject(&mut args, "topic", subject);
            found("gt_get_docs", args, format!("detected docs verb for {}", lib.name), 0.95)
        }
        "gt_resolve_library" => {
            let name = library.map_or_else(|| first_word(text), |l| l.alias.clone());
            put(&mut args, "libraryName", name);
            found("gt_resolve_library", args, "detected lookup intent".to_string(), 0.8)
        }
        "gt_batch_resolve" => {
            let names = batch_names(text);
            if names.is_empty() {
                // gt_batch_resolve requires a non-empty libraryNames array.
                return search_fallback("batch-resolve", top, raw);
            }
            let reason = format!("detected batch-resolve verb (\"{word}\") with {} library name(s)", names.len());
            put(&mut args, "libraryNames", json!(names));
            found("gt_batch_resolve", args, reason, 0.82)
        }
        tool => {
            // gt_snippets requires libraryId: without one the recommendation would fail the target schema.
            if tool == "gt_snippets" && library.is_none() {
                return search_fallback("snippets", top, raw);
            }
            if tool == "gt_search" {
                put(&mut args, "query", topic.unwrap_or(text));
            }
            if let ("gt_snippets", Some(lib)) = (tool, library) {
                put(&mut args, "libraryId", lib.id.as_str());
                put_subject(&mut args, "topic", subject);
            }
            found(tool, args, format!("detected verb (\"{word}\")"), 0.75)
        }
    }
}
