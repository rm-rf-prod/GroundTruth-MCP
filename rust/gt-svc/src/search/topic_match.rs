//! `src/services/search/topic-match.ts`: curated documentation topics a freeform query names.

use gt_core::rx::{Rx, escape};
use gt_core::s16::{self, u};
use gt_sources::topic_url_map;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

/// A matching topic as the original returns it: the table entry with its score.
#[derive(Debug, Clone, PartialEq)]
pub struct TopicMatch {
    pub patterns: Vec<String>,
    pub urls: Vec<String>,
    pub name: String,
    pub score: usize,
}

/// Compiled word-boundary regexes of the short patterns; cleared at 500 entries like the original's map.
static PATTERN_CACHE: LazyLock<Mutex<HashMap<String, Arc<Rx>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn short_pattern(pattern: &str) -> Option<Arc<Rx>> {
    let mut cache = PATTERN_CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(re) = cache.get(pattern) {
        return Some(Arc::clone(re));
    }
    let escaped = s16::string(&escape(&u(pattern)));
    let source = format!(r"(?:^|[\s,;:()\[\]/]){escaped}(?:$|[\s,;:()\[\]/])");
    // INFALLIBLE: the pattern is escaped, so it always compiles; a failure would be a matcher bug.
    let re = Arc::new(Rx::try_new(&source, "i").ok()?);
    if cache.len() >= 500 {
        cache.clear();
    }
    cache.insert(pattern.to_string(), Arc::clone(&re));
    Some(re)
}

/// `matchesPattern`: long and multi-word patterns match as substrings; short ones only as whole words, so
/// "ts" never matches "robots" or "events".
fn matches_pattern(query: &str, pattern: &str) -> bool {
    if pattern.encode_utf16().count() >= 5 || pattern.contains(' ') {
        return query.contains(pattern);
    }
    short_pattern(pattern).is_some_and(|re| re.test(&u(query)))
}

/// `findTopicUrls`: up to three topics, best score first.
pub fn find_topic_urls(query: &str) -> Vec<TopicMatch> {
    let lowered = query.to_lowercase();
    let mut matches: Vec<TopicMatch> = topic_url_map()
        .iter()
        .filter_map(|topic| {
            let score: usize =
                topic.patterns.iter().filter(|pattern| matches_pattern(&lowered, pattern)).map(|pattern| pattern.split(' ').count()).sum();
            (score > 0).then(|| TopicMatch { patterns: topic.patterns.clone(), urls: topic.urls.clone(), name: topic.name.clone(), score })
        })
        .collect();
    matches.sort_by_key(|m| std::cmp::Reverse(m.score));
    // Specificity gate: a multi-word match drops the single-word generic co-matches, so "OWASP SQL injection
    // prevention" does not also return the generic PostgreSQL "sql" page. A best score of 1 keeps all.
    let max = matches.first().map_or(0, |m| m.score);
    if max >= 2 {
        matches.retain(|m| m.score >= 2);
    }
    matches.truncate(3);
    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(query: &str) -> Vec<String> {
        find_topic_urls(query).into_iter().map(|m| m.name).collect()
    }

    #[test]
    fn short_patterns_match_whole_words_only() {
        assert!(matches_pattern("what is ts", "ts"));
        assert!(!matches_pattern("robots and events", "ts"));
        assert!(matches_pattern("(csp)", "csp"));
        assert!(matches_pattern("see a.b here", "a.b") && !matches_pattern("axb", "a.b"));
    }

    #[test]
    fn a_specific_match_drops_generic_co_matches() {
        let owasp = names("OWASP SQL injection prevention");
        assert!(owasp.iter().any(|n| n == "OWASP SQL Injection"));
        assert!(find_topic_urls("zzz qqq nothing").is_empty());
        assert!(names("sql").len() <= 3);
    }

    #[test]
    fn the_result_keeps_the_table_entry_and_its_score() {
        let found = find_topic_urls("sql injection");
        let first = found.first().expect("a match");
        assert!(first.score >= 2 && !first.patterns.is_empty() && !first.urls.is_empty());
    }
}
