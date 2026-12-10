//! src/utils/evidence/render.ts: the evidence footer and the weak-evidence note (gt-evidence has the outline and the
//! honest miss).

use gt_core::s16::U;
use gt_net::logger::iso_now;
use gt_tools_audit::cat;
use gt_tools_audit::support::text::join;
use gt_utils::evidence_gate::EvidenceCheck;
use serde_json::{Value, json};

/// EvidenceSource.
#[derive(Clone, Debug, PartialEq)]
pub struct EvidenceSource {
    pub url: String,
    pub source_type: Option<String>,
    pub fetched_at: Option<String>,
}

/// `s.slice(0, 10)` of an ISO timestamp.
fn day(iso: &str) -> String {
    iso.encode_utf16()
        .take(10)
        .map(|c| char::from_u32(u32::from(c)).unwrap_or('\u{fffd}'))
        .collect()
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

/// `buildEvidenceBlock({ sources, topic, check, escalated })`: `check` is only read when `topic` is not empty.
pub fn build_evidence_block(
    sources: &[EvidenceSource],
    topic: &str,
    check: Option<&EvidenceCheck>,
    escalated: bool,
) -> U {
    let mut seen: Vec<&str> = Vec::new();
    let unique: Vec<&EvidenceSource> = sources
        .iter()
        .filter(|s| {
            if s.url.is_empty() || seen.contains(&s.url.as_str()) {
                return false;
            }
            seen.push(&s.url);
            true
        })
        .take(8)
        .collect();
    let mut lines: Vec<U> = ["", "---", "", "## Evidence"]
        .iter()
        .map(|l| cat!(*l))
        .collect();
    lines.push(cat!("- Fetched live ", day(&iso_now())));
    for s in unique {
        let mut meta: Vec<String> = Vec::new();
        if let Some(kind) = s.source_type.as_deref().filter(|k| !k.is_empty()) {
            meta.push(kind.to_owned());
        }
        if let Some(at) = s.fetched_at.as_deref().filter(|a| !a.is_empty()) {
            meta.push(format!("fetched {}", day(at)));
        }
        let tail = if meta.is_empty() {
            String::new()
        } else {
            format!(" ({})", meta.join(", "))
        };
        lines.push(cat!("- Source: ", s.url.as_str(), tail));
    }
    if let (false, Some(check)) = (topic.is_empty(), check) {
        let mut signals: Vec<&str> = Vec::new();
        if check.topic_in_heading {
            signals.push("headings");
        }
        if check.topic_in_code {
            signals.push("code blocks");
        }
        let place = if signals.is_empty() {
            String::new()
        } else {
            format!(", present in {}", signals.join(" + "))
        };
        let (found, missing) = (check.matched_tokens.len(), check.missing_tokens.len());
        lines.push(cat!(
            "- Topic coverage: ",
            found,
            "/",
            found + missing,
            " terms, ",
            check.occurrences,
            " occurrence",
            plural(check.occurrences),
            place
        ));
        if missing > 0 {
            lines.push(cat!(
                "- Terms not found in source: ",
                check.missing_tokens.join(", ")
            ));
        }
    }
    if escalated {
        lines.push(cat!(
            "- Retrieval: topic-targeted deep fetch (initial page lacked sufficient topic evidence)"
        ));
    }
    join(&lines, "\n")
}

/// `weakEvidenceNote(check)`: the header line for content that failed the evidence bar.
pub fn weak_evidence_note(check: &EvidenceCheck) -> U {
    let why = if check.occurrences >= 3 && !check.missing_tokens.is_empty() {
        format!("not found in source: {}.", check.missing_tokens.join(", "))
    } else {
        format!(
            "topic terms appear only sparsely ({} occurrence{}).",
            check.occurrences,
            plural(check.occurrences)
        )
    };
    cat!(
        "> Evidence: Weak \u{2014} ",
        why,
        " Verify against the source before relying on this."
    )
}

/// The `evidence` object of a structured answer: the verdict of the check, `untargeted` without a topic.
pub fn summarize(check: &EvidenceCheck, topic: &str, escalated: bool) -> Value {
    let verdict = if topic.is_empty() {
        "untargeted"
    } else if check.ok {
        "strong"
    } else if check.match_ratio > 0.0 {
        "weak"
    } else {
        "miss"
    };
    json!({
        "ok": check.ok,
        "matchRatio": check.match_ratio,
        "occurrences": check.occurrences,
        "matchedTokens": check.matched_tokens,
        "missingTokens": check.missing_tokens,
        "escalated": escalated,
        "verdict": verdict,
    })
}
