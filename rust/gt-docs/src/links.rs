//! `src/services/links.ts`: topic relevance of a page and the ranking of its links (ranking in `links/rank.rs`).

mod rank;

pub use rank::{Link, ScoredLink, build_topic_urls, extract_internal_links, rank_links_for_topic};

use crate::topic_tokens::{expand_topic_tokens, identifier_stems, topic_identifiers};
use gt_core::evidence::{count_token_hits, strip_url_noise};
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use gt_core::scan16::{strip_bare_urls, strip_md_links};
use gt_core::tokenize::tokenize_str;
use std::sync::LazyLock;

struct Patterns {
    not_phrase: Rx,
    not_slash_slug: Rx,
}

static P: LazyLock<Patterns> = LazyLock::new(|| Patterns {
    not_phrase: fixed(r"[^a-z0-9\s]", "g"),
    not_slash_slug: fixed(r"[^a-z0-9/]", "g"),
});

fn lower(text: &str) -> U {
    s16::lower(&u(text))
}

fn hits(haystack: &[u16], token: &str) -> Result<bool, String> {
    Ok(count_token_hits(haystack, &u(token))? > 0)
}

/// `scoreTopicRelevance`: how much of the topic (words, identifiers, adjacent word pairs) the prose of a page
/// carries, links and bare URLs left out.
pub fn score_topic_relevance(content: &str, topic: &str) -> Result<f64, String> {
    let topic_tokens = tokenize_str(topic);
    // KV, vi.mock: terms tokenize() drops or splits, matched whole at a word start.
    let ids: Vec<String> = topic_identifiers(topic)
        .into_iter()
        .filter(|id| !topic_tokens.contains(id))
        .collect();
    let total = topic_tokens.len() + ids.len();
    if total == 0 {
        return Ok(1.0);
    }
    let p = &*P;
    let prose = s16::lower(&strip_bare_urls(&strip_md_links(&u(content)), &[]));
    let mut found = topic_tokens
        .iter()
        .filter(|t| s16::includes(&prose, t))
        .count();
    for id in &ids {
        found += usize::from(hits(&prose, id)?);
    }
    let token_score = found as f64 / total as f64;
    if topic_tokens.len() < 2 {
        return Ok(token_score);
    }
    let mut phrases: Vec<String> = topic_tokens
        .windows(2)
        .map(|pair| format!("{} {}", pair[0], pair[1]))
        .collect();
    let spaced = p.not_phrase.replace_all_lit(&lower(topic), &u(" "));
    let full = s16::trim(&spaced);
    if full.len() >= 5 {
        phrases.push(s16::string(full));
    }
    let phrase_found = phrases
        .iter()
        .filter(|phrase| s16::includes(&prose, phrase))
        .count();
    let phrase_score = if phrases.is_empty() {
        0.0
    } else {
        phrase_found as f64 / phrases.len() as f64
    };
    Ok((token_score * 0.4 + phrase_score * 0.6).min(1.0))
}

/// `hasTopicIdentifiers`: every identifier of the topic (vi.mock, KV) appears as written in the prose or link text.
pub fn has_topic_identifiers(content: &str, topic: &str) -> Result<bool, String> {
    let ids = topic_identifiers(topic);
    if ids.is_empty() {
        return Ok(true);
    }
    let prose = s16::lower(&strip_url_noise(&u(content)));
    for id in &ids {
        if !hits(&prose, id)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `topicLinkScorer(topic)`: scores a link title and URL against a topic, for both link rankers.
pub struct TopicLinkScorer {
    words: Vec<String>,
    ids: Vec<U>,
    stems: Vec<U>,
}

/// Words are synonym-expanded substrings, so a "migration" query finds "Upgrade guide". Identifiers tokenize()
/// drops or splits (KV, vi.mock) must sit at a word start. CamelCase stems only break ties: they never admit a
/// link that matched nothing. `None` when the topic has neither.
pub fn topic_link_scorer(topic: &str) -> Option<TopicLinkScorer> {
    let ids = topic_identifiers(topic);
    let words: Vec<String> = expand_topic_tokens(&tokenize_str(topic))
        .into_iter()
        .filter(|w| !ids.contains(w))
        .collect();
    if words.len() + ids.len() == 0 {
        return None;
    }
    Some(TopicLinkScorer {
        words,
        ids: ids.iter().map(|w| u(w)).collect(),
        stems: identifier_stems(topic).iter().map(|w| u(w)).collect(),
    })
}

impl TopicLinkScorer {
    pub fn score(&self, text: &str, url: &str) -> Result<f64, String> {
        let raw = lower(&format!("{text} {url}"));
        let spaced = P.not_slash_slug.replace_all_lit(&lower(url), &u(" "));
        let flat = [lower(text), u(" "), spaced].concat();
        let mut score = 0.0;
        for word in &self.words {
            if s16::includes(&flat, word) {
                score += 10.0;
            }
        }
        for id in &self.ids {
            if count_token_hits(&raw, id)? > 0 {
                score += 10.0;
            }
        }
        if score > 0.0 {
            for stem in &self.stems {
                if count_token_hits(&raw, stem)? > 0 {
                    score += 1.0;
                }
            }
        }
        Ok(score)
    }
}
