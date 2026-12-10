//! quality.ts: how well fetched content covers the topic, structure, source and version.

use super::tokens::substantive_tokens;
use super::year::current_year;
use gt_core::evidence::{count_token_hits, normalize_for_matching, strip_url_noise};
use gt_core::rx::{Rx, escape, fixed};
use gt_core::s16::{self, u};
use gt_core::scan16_lines::{count_headings, count_list_items};
use serde_json::{Value, json};
use std::sync::LazyLock;

static FENCE: LazyLock<Rx> = LazyLock::new(|| fixed("```", ""));

fn source_weight(kind: &str) -> f64 {
    match kind {
        "llms-txt" | "llms-full-txt" => 1.0,
        "deep-fetch" => 0.9,
        "jina" => 0.8,
        "github-readme" => 0.7,
        "direct" => 0.5,
        "npm" => 0.4,
        _ => 0.5,
    }
}

fn version_relevance(content: &[u16], versions: &[String]) -> Result<f64, String> {
    let norms: Vec<Vec<u16>> = versions
        .iter()
        .map(|v| {
            let v = u(v);
            let v = if v.first().is_some_and(|c| *c == 118 || *c == 86) {
                &v[1..]
            } else {
                &v[..]
            };
            s16::trim(v).to_vec()
        })
        .filter(|v| !v.is_empty())
        .collect();
    if norms.is_empty() {
        return Ok(1.0);
    }
    let head = &content[..(content.len() / 3).max(400).min(content.len())];
    let mut hits = 0.0;
    for v in &norms {
        let src = [u("(?<![\\d.])").as_slice(), &escape(v), &u("(?![\\d])")].concat();
        if Rx::try_new(&s16::string(&src), "")?.test(head) {
            hits += 1.0;
        }
    }
    if hits == 0.0 {
        return Ok(0.3);
    }
    Ok(0.7 + 0.3 * (hits / norms.len() as f64))
}

/// computeQualityScore.
pub fn compute_quality_score(
    content: &str,
    topic: &str,
    source_type: &str,
    versions: Option<&[String]>,
) -> Result<Value, String> {
    let text = u(content);
    let topic_tokens = substantive_tokens(topic);
    let mut coverage = 1.0;
    if !topic_tokens.is_empty() {
        let lower = normalize_for_matching(&strip_url_noise(&text));
        let mut found = 0.0;
        for t in &topic_tokens {
            if count_token_hits(&lower, &u(t))? > 0 {
                found += 1.0;
            }
        }
        coverage = found / topic_tokens.len() as f64;
    }
    let headings = count_headings(&text);
    let code_blocks = FENCE.all(&text).len() as f64 / 2.0;
    let has_structure = if headings >= 2 {
        1.0
    } else if headings >= 1 {
        0.6
    } else {
        0.2
    };
    let has_code = if code_blocks >= 1.0 { 1.0 } else { 0.5 };
    let structure = (has_structure + has_code) / 2.0;
    let source = source_weight(source_type);
    let len = text.len();
    let length_score = if len < 200 {
        0.2
    } else if len < 500 {
        0.5
    } else if len <= 15000 {
        1.0
    } else if len <= 30000 {
        0.8
    } else {
        0.6
    };
    let year = current_year();
    let fresh = if s16::includes(&text, &year.to_string())
        || s16::includes(&text, &(year - 1).to_string())
    {
        0.05
    } else {
        0.0
    };
    let density = if len > 0 {
        (code_blocks / (len as f64 / 2000.0)).min(1.0)
    } else {
        0.0
    };
    let density_bonus = if density > 0.3 {
        0.05
    } else if density > 0.1 {
        0.02
    } else {
        0.0
    };
    let items = count_list_items(&text);
    let list_bonus = if items >= 5 {
        0.05
    } else if items >= 2 {
        0.02
    } else {
        0.0
    };
    let raw = coverage * 0.35
        + structure * 0.2
        + source * 0.2
        + length_score * 0.15
        + fresh
        + density_bonus
        + list_bonus;
    let factor = match versions {
        Some(v) if !v.is_empty() => version_relevance(&text, v)?,
        _ => 1.0,
    };
    let score = raw * factor;
    let mut hints: Vec<&str> = Vec::new();
    if factor < 0.5 {
        hints.push("Content does not reference the requested version -- it may be from a different release; verify against the official upgrade guide");
    }
    if coverage < 0.5 {
        hints.push("Try a more specific topic");
    }
    if source < 0.6 {
        hints.push("Try gt_resolve_library for a more accurate library ID");
    }
    if length_score < 0.5 {
        hints.push("Content is sparse -- try gt_search for alternative sources");
    }
    if has_structure < 0.6 {
        hints
            .push("Content lacks structure -- may be a README, try the official docs URL directly");
    }
    Ok(json!({ "score": (score.min(1.0) * 100.0).round() / 100.0, "hints": hints }))
}
