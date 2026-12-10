//! `src/services/llms-index.ts`: index pages (llms.txt) and the links worth following in them.

use crate::links::topic_link_scorer;
use crate::topic_tokens::identifier_stems;
use gt_core::evidence::count_token_hits;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, u};
use gt_core::scan16_lines::link_line;
use std::sync::LazyLock;
use url::Url;

mod nested;

pub use nested::{NestedIndex, follow_nested_llms_index};

struct Patterns {
    link: Rx,
    index_page: Rx,
    llms_link: Rx,
}

static P: LazyLock<Patterns> = LazyLock::new(|| Patterns {
    link: fixed(r"\[([^\]]+)\]\((https?:\/\/[^)]+|\/[^)\s]+)\)", "g"),
    // index.md / README pages are named by their directory.
    index_page: fixed(r"^(?:index|readme)(?:\.\w+)?$", "i"),
    llms_link: fixed(r"\]\((https?:\/\/[^)\s]+llms(?:-full)?\.txt)\)", "g"),
});

/// `isIndexContent`: a TOC page (a list of links) rather than documentation. Root-relative links count too: many
/// llms.txt indexes (zustand, vitepress sites) link their pages as `[title](/path)`.
pub fn is_index_content(content: &str) -> bool {
    let text = u(content);
    let lines: Vec<&[u16]> = s16::split_lit(&text, "\n")
        .into_iter()
        .filter(|line| !s16::trim(line).is_empty())
        .collect();
    if lines.len() < 5 {
        return false;
    }
    let linked = lines.iter().filter(|line| link_line(line)).count();
    linked as f64 / lines.len() as f64 > 0.5
}

struct IndexLink {
    url: String,
    text: String,
    score: f64,
}

fn path_segments(url: &str) -> Vec<String> {
    Url::parse(url).map_or_else(
        |_| Vec::new(),
        |parsed| {
            parsed
                .path()
                .split('/')
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect()
        },
    )
}

fn shared_prefix(a: &[String], b: &[String]) -> usize {
    a.iter().zip(b).take_while(|(x, y)| x == y).count()
}

/// Same page under another framework, version or locale: at most one path segment differs, and it is not the
/// one naming the page (/kv/index.md and /d1/index.md are two pages).
fn is_copy(a: &[String], b: &[String]) -> bool {
    if a.is_empty() || a.len() != b.len() {
        return false;
    }
    let differ: Vec<usize> = (0..a.len()).filter(|i| a[*i] != b[*i]).collect();
    let last_is_index = a.last().is_some_and(|last| P.index_page.test(&u(last)));
    let page = a.len() as i64 - if last_is_index { 2 } else { 1 };
    differ.is_empty() || (differ.len() == 1 && (differ[0] as i64) < page)
}

/// The top `limit` links, one per page. TanStack lists each guide once per framework (react, solid, vue, ...):
/// copies count once, as the equally scored copy sharing the longest path prefix with `near`.
fn pick_distinct(ranked: &[IndexLink], near: &[String], limit: usize) -> Vec<String> {
    let mut picked: Vec<(&IndexLink, Vec<String>, usize)> = Vec::new();
    for link in ranked {
        let segs = path_segments(&link.url);
        let closeness = shared_prefix(&segs, near);
        match picked
            .iter()
            .position(|(_, other, _)| is_copy(other, &segs))
        {
            None if picked.len() < limit => picked.push((link, segs, closeness)),
            None => {}
            Some(i) if picked[i].0.score == link.score && closeness > picked[i].2 => {
                picked[i] = (link, segs, closeness);
            }
            Some(_) => {}
        }
    }
    picked
        .into_iter()
        .map(|(link, _, _)| link.url.clone())
        .collect()
}

/// `rankIndexLinks`: the best-matching URLs of an index page for a topic, one per page: of the framework copies
/// of a guide, the one nearest `docs_url` (else `base_url`).
pub fn rank_index_links(
    content: &str,
    topic: &str,
    base_url: Option<&str>,
    docs_url: Option<&str>,
) -> Result<Vec<String>, String> {
    let text = u(content);
    let mut links: Vec<IndexLink> = Vec::new();
    for m in P.link.all(&text) {
        let (label, raw) = (
            m.get(&text, 1).unwrap_or(&[]),
            s16::string(m.get(&text, 2).unwrap_or(&[])),
        );
        let url = if raw.starts_with('/') {
            let Some(base) = base_url
                .filter(|b| !b.is_empty())
                .and_then(|b| Url::parse(b).ok())
            else {
                continue;
            };
            let Ok(resolved) = Url::options().base_url(Some(&base)).parse(&raw) else {
                continue;
            };
            resolved.to_string()
        } else {
            raw
        };
        links.push(IndexLink {
            url,
            text: s16::string(&s16::lower(label)),
            score: 0.0,
        });
    }
    if topic.is_empty() || links.is_empty() {
        return Ok(links.iter().take(5).map(|l| l.url.clone()).collect());
    }
    // Synonym-expanded so "migration" queries match "Upgrade guide" links.
    let Some(scorer) = topic_link_scorer(topic) else {
        return Ok(Vec::new());
    };
    for link in &mut links {
        link.score = scorer.score(&link.text, &link.url)?;
    }
    // An identifier no link names (watchEffect) is usually documented on the page its words name (Watchers).
    // Titles only: URLs repeat the library's own name.
    if !links.iter().any(|l| l.score > 0.0) {
        let stems = identifier_stems(topic);
        for link in &mut links {
            let mut named = 0.0;
            for stem in &stems {
                if count_token_hits(&u(&link.text), &u(stem))? > 0 {
                    named += 1.0;
                }
            }
            link.score = named;
        }
    }
    // A score most links reach comes from a word in every URL ("query" in tanstack.com/query/...): when some
    // links score higher, only those count.
    let mut counts: Vec<(f64, usize)> = Vec::new();
    for link in &links {
        match counts.iter_mut().find(|(score, _)| *score == link.score) {
            Some((_, n)) => *n += 1,
            None => counts.push((link.score, 1)),
        }
    }
    let common = counts
        .iter()
        .find(|(_, n)| *n as f64 > links.len() as f64 / 2.0)
        .map_or(0.0, |(score, _)| *score);
    let floor = if links.iter().any(|l| l.score > common) {
        common
    } else {
        0.0
    };
    let mut ranked: Vec<IndexLink> = links.into_iter().filter(|l| l.score > floor).collect();
    ranked.sort_by(|a, b| b.score.total_cmp(&a.score));
    let near = path_segments(docs_url.or(base_url).unwrap_or(""));
    Ok(pick_distinct(&ranked, &near, 5))
}
