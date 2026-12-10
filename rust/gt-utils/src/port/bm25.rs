//! bm25.ts: section scoring with a per-section token cache (index-parallel, as the
//! original keys it by object identity).

use super::sections::Section;
use gt_core::s16::{self, string};
use gt_core::scan16::fence_blocks;
use gt_core::tokenize::{TokenList, tokenize_list, tokenize_str};
use std::collections::HashMap;

pub struct Tokens {
    pub heading: TokenList,
    pub content: TokenList,
}

/// buildTokenCache for well-formed sections.
pub fn token_cache(sections: &[Section]) -> Vec<Tokens> {
    sections
        .iter()
        .map(|s| Tokens {
            heading: tokenize_list(&string(&s.heading)),
            content: tokenize_list(&string(s16::head(&s.content, 3000))),
        })
        .collect()
}

pub fn score(
    section: &Section,
    query: &[String],
    idf: &HashMap<String, f64>,
    avg_doc_len: f64,
    c: &Tokens,
) -> f64 {
    if query.is_empty() {
        return 0.0;
    }
    let (k1, b) = (1.5, 0.75);
    let doc_len = c.content.len() as f64;
    let len_norm = 1.0 - b + b * (doc_len / avg_doc_len.max(1.0));
    let mut score = 0.0;
    for qt in query {
        let term_idf = idf.get(qt).copied().unwrap_or(1.0);
        let heading_hits = c
            .heading
            .iter()
            .filter(|t| *t == qt.as_str() || t.starts_with(qt.as_str()))
            .count() as f64;
        if heading_hits > 0.0 {
            let tf = (heading_hits * (k1 + 1.0)) / (heading_hits + k1 * len_norm);
            score += term_idf * tf * 5.0;
        }
        let exact = c.content.iter().filter(|t| *t == qt.as_str()).count() as f64;
        let sub = c
            .content
            .iter()
            .filter(|t| *t != qt.as_str() && t.contains(qt.as_str()))
            .count() as f64;
        let total = exact + sub * 0.5;
        if total > 0.0 {
            let tf = (total * (k1 + 1.0)) / (total + k1 * len_norm);
            score += term_idf * tf;
        }
    }
    for (start, end) in fence_blocks(&section.content, 10) {
        let block = &section.content[start..end];
        let tokens = tokenize_str(&string(s16::head(block, 800)));
        if query.iter().any(|qt| tokens.contains(qt)) {
            score += 5.0;
            break;
        }
    }
    if section.level <= 2.0 {
        score += 1.0;
    }
    score
}

/// buildIDF: log((N - df + 0.5) / (df + 0.5) + 1) per query token, in first-seen order.
pub fn build_idf(count: usize, query: &[String], cache: &[Tokens]) -> Vec<(String, f64)> {
    let mut out: Vec<(String, f64)> = Vec::new();
    for qt in query {
        let df = cache
            .iter()
            .filter(|c| {
                c.heading
                    .iter()
                    .chain(c.content.iter())
                    .any(|t| t == qt.as_str() || t.contains(qt.as_str()))
            })
            .count() as f64;
        let value = libm::log((count as f64 - df + 0.5) / (df + 0.5) + 1.0);
        match out.iter_mut().find(|(k, _)| k == qt) {
            Some(e) => e.1 = value,
            None => out.push((qt.clone(), value)),
        }
    }
    out
}
