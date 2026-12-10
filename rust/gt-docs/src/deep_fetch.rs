//! `src/services/deep-fetch.ts`: follows a topic from a docs result to the pages that cover it.

#[cfg(feature = "utils")]
mod pipeline;

#[cfg(feature = "utils")]
pub use crate::deep_fetch_pages::fetch_multiple_pages;
pub use crate::links::{
    build_topic_urls, extract_internal_links, rank_links_for_topic, score_topic_relevance,
};
#[cfg(feature = "utils")]
pub use pipeline::{deep_fetch_for_topic, deep_fetch_for_topic_within};

use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use std::sync::LazyLock;

static CONJUNCTION: LazyLock<Rx> = LazyLock::new(|| fixed(r"\s+(?:and|&|\+|vs\.?|or)\s+", "i"));

/// `splitTopics`: "a and b" into its parts; parts under three characters are dropped.
pub fn split_topics(topic: &str) -> Vec<String> {
    let units = u(topic);
    let parts: Vec<U> = CONJUNCTION
        .split(&units)
        .into_iter()
        .map(|part| s16::trim(part).to_vec())
        .filter(|part| !part.is_empty())
        .collect();
    if parts.len() <= 1 {
        return vec![topic.to_string()];
    }
    parts
        .into_iter()
        .filter(|part| part.len() >= 3)
        .map(|part| s16::string(&part))
        .collect()
}
