//! extract.ts: topic-relevant sections within a character budget.

use super::bm25::{build_idf, score, token_cache};
use super::sections::{Section, parse_sections};
use super::tokens::expand_topic_tokens;
use crate::js;
use gt_core::jsval::slice_end;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use gt_core::tokenize::tokenize_str;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::LazyLock;

static IMAGES: LazyLock<Rx> = LazyLock::new(|| fixed(r"!\[[^\]]*\]\([^)]*\)", ""));
static EMPTY_LINKS: LazyLock<Rx> = LazyLock::new(|| fixed(r"\[\s*\]\([^)]*\)", ""));

/// DEFAULT_TOKEN_LIMIT: intEnv("GT_TOKEN_LIMIT", 8000).
pub fn default_token_limit() -> Result<f64, String> {
    super::env_int::int_env("GT_TOKEN_LIMIT", 8000.0, 0.0)
}

fn section_text(s: &Section) -> U {
    if s.heading.is_empty() {
        s.content.clone()
    } else {
        [u("## ").as_slice(), &s.heading, &[10], &s.content].concat()
    }
}

fn close_fences(mut text: U) -> U {
    for fence in ["```", "~~~"] {
        if (s16::split_lit(&text, fence).len() - 1) % 2 == 1 {
            text.push(10);
            text.extend(u(fence));
        }
    }
    text
}

fn result(text: &[u16], truncated: bool) -> Value {
    json!({ "text": s16::out(text), "truncated": truncated })
}

pub fn extract(content: &str, topic: &str, token_limit: f64) -> Value {
    let char_limit = (token_limit * 3.8).floor();
    let stripped = EMPTY_LINKS.replace_all_lit(&IMAGES.replace_all_lit(&u(content), &[]), &[]);
    if stripped.len() as f64 <= char_limit {
        return result(&stripped, false);
    }
    let query = expand_topic_tokens(&tokenize_str(topic));
    if query.is_empty() {
        return result(&stripped[..slice_end(stripped.len(), char_limit)], true);
    }
    let mut sections = parse_sections(&stripped);
    let cache = token_cache(&sections);
    let total: f64 = cache.iter().map(|c| c.content.len() as f64).sum();
    let avg = total / (sections.len() as f64).max(1.0);
    let idf: HashMap<String, f64> = build_idf(sections.len(), &query, &cache)
        .into_iter()
        .collect();
    for (s, c) in sections.iter_mut().zip(&cache) {
        s.score = score(s, &query, &idf, avg, c);
    }
    let with_body: Vec<usize> = (0..sections.len())
        .filter(|&i| {
            !s16::trim(&sections[i].content).is_empty()
                || s16::starts_with(&sections[i].heading, "Source: ")
        })
        .collect();
    let mut sorted = if with_body.is_empty() {
        (0..sections.len()).collect()
    } else {
        with_body
    };
    js::sort(&mut sorted, |a, b| sections[*b].score - sections[*a].score);
    let mut picked: Vec<usize> = Vec::new();
    let mut used = 0.0_f64;
    let floor = 0.25 * sorted.first().map_or(0.0, |i| sections[*i].score);
    let mut skipped = false;
    for &i in &sorted {
        let s = &sections[i];
        if !picked.is_empty() && s.score - if s.level <= 2.0 { 1.0 } else { 0.0 } <= 0.0 {
            continue;
        }
        let len = section_text(s).len() as f64;
        if used + len > char_limit {
            if picked.is_empty() {
                picked.push(i);
                break;
            }
            if s.score >= floor {
                skipped = true;
            }
            if char_limit - used < 400.0 {
                break;
            }
            continue;
        }
        picked.push(i);
        used += len;
    }
    picked.sort_unstable();
    let parts: Vec<U> = picked.iter().map(|&i| section_text(&sections[i])).collect();
    let refs: Vec<&[u16]> = parts.iter().map(Vec::as_slice).collect();
    let joined = s16::join(&refs, "\n---\n");
    let text = close_fences(joined[..slice_end(joined.len(), char_limit)].to_vec());
    result(&text, skipped || joined.len() as f64 > char_limit)
}
