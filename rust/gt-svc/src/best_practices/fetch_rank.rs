//! `rankKnownUrls` of `src/services/best-practices/fetch.ts`.

use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, u};
use gt_utils::port::expand_topic_tokens;
use std::cmp::Reverse;
use std::sync::LazyLock;

static SPACES: LazyLock<Rx> = LazyLock::new(|| fixed(r"\s+", ""));
static VERSION: LazyLock<Rx> = LazyLock::new(|| fixed(r"^v?\d+(?:\.\d+)*$", ""));

/// Rank the curated and registry URLs against the topic. When NONE of them mention a topic term those canonical pages
/// are unlikely to be on-topic, so they are deferred: the topic-slug, sitemap and deep-fetch paths run first and the
/// curated pages become a last resort. Returns the targets and whether they are deferred.
pub(super) fn rank_known_urls(known: &[String], topic: &str) -> Result<(Vec<String>, bool), String> {
    if topic.is_empty() {
        return Ok((known.to_vec(), false));
    }
    // Short version tokens ("v4", "v3") stay: they are the signal that distinguishes a migration page.
    let lowered = s16::lower(&u(topic));
    let words = SPACES.split(&lowered).into_iter().filter(|w| VERSION.test(w) || w.len() > 2).map(s16::string).collect();
    let words = expand_topic_tokens(words)?;
    let mut scored: Vec<(usize, &String)> = known
        .iter()
        .map(|url| {
            let lowered = s16::lower(&u(url));
            (words.iter().filter(|w| s16::includes(&lowered, w)).count(), url)
        })
        .collect();
    scored.sort_by_key(|(score, _)| Reverse(*score));
    let deferred = scored.first().is_none_or(|(score, _)| *score == 0);
    let mut targets: Vec<String> = Vec::new();
    for (_, url) in scored {
        if !targets.contains(url) {
            targets.push(url.clone());
        }
    }
    Ok((targets, deferred))
}
