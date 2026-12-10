//! checkEvidence (src/utils/evidence/match.ts): the "never generic" gate on final text, shared by the tool crates.
//! The evidence-rs unit keeps it in TypeScript (EvidenceCheck type); the helpers underneath are the shared ones.

use crate::port::{substantive_tokens, token_variants, topic_identifiers};
use gt_core::evidence::{count_token_hits, normalize_for_matching, strip_url_noise};
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use gt_core::scan16::fence_blocks;
use std::sync::LazyLock;

static SOURCE_LINE: LazyLock<Rx> = LazyLock::new(|| fixed(r"^(?:#{1,6} |> )Source:.*$", "m"));
static HEADING: LazyLock<Rx> = LazyLock::new(|| fixed(r"^#{1,4}\s+.+$", "m"));

/// EvidenceCheck.
#[derive(Debug, PartialEq)]
pub struct EvidenceCheck {
    pub ok: bool,
    pub match_ratio: f64,
    pub occurrences: usize,
    pub matched_tokens: Vec<String>,
    pub missing_tokens: Vec<String>,
    pub topic_in_heading: bool,
    pub topic_in_code: bool,
}

/// A haystack twice: hump-split words, and verbatim for identifiers (left empty when the topic has none).
struct Field {
    words: U,
    verbatim: U,
}

fn field(text: &[u16], identifiers: bool) -> Field {
    Field {
        words: normalize_for_matching(text),
        verbatim: if identifiers {
            s16::lower(text)
        } else {
            U::new()
        },
    }
}

/// `content.match(/```[\s\S]*?```/g)`, joined with a newline.
fn fenced(content: &[u16]) -> U {
    let parts: Vec<&[u16]> = fence_blocks(content, usize::MAX)
        .into_iter()
        .map(|(a, b)| &content[a..b])
        .collect();
    s16::join(&parts, "\n")
}

/// `text.match(re)` with the g flag, joined with a newline.
fn matches_joined(re: &Rx, text: &[u16]) -> U {
    let parts: Vec<&[u16]> = re
        .all(text)
        .iter()
        .map(|m| &text[m.start()..m.end()])
        .collect();
    s16::join(&parts, "\n")
}

fn hits(f: &Field, token: &str, ids: &[String]) -> Result<usize, String> {
    if ids.iter().any(|id| id == token) {
        return count_token_hits(&f.verbatim, &u(token));
    }
    let mut best = 0;
    for variant in token_variants(token.to_owned())? {
        best = best.max(count_token_hits(&f.words, &u(&variant))?);
    }
    Ok(best)
}

/// `terms.some(t => hits(f, t) > 0)`.
fn any_hit(f: &Field, terms: &[&String], ids: &[String]) -> Result<bool, String> {
    for token in terms {
        if hits(f, token, ids)? > 0 {
            return Ok(true);
        }
    }
    Ok(false)
}

/// checkEvidence(content, topic); the error is a matcher failure the original would throw.
pub fn check_evidence(content: &[u16], topic: &str) -> Result<EvidenceCheck, String> {
    let ids = topic_identifiers(topic.to_owned())?;
    let tokens: Vec<String> = substantive_tokens(topic.to_owned())?
        .into_iter()
        .filter(|t| !ids.contains(t))
        .collect();
    if tokens.len() + ids.len() == 0 {
        return Ok(EvidenceCheck {
            ok: true,
            match_ratio: 1.0,
            occurrences: 0,
            matched_tokens: vec![],
            missing_tokens: vec![],
            topic_in_heading: false,
            topic_in_code: false,
        });
    }
    let prose = strip_url_noise(&SOURCE_LINE.replace_all_lit(content, &[]));
    let has_ids = !ids.is_empty();
    let (body, headings, code) = (
        field(&prose, has_ids),
        field(&matches_joined(&HEADING, &prose), has_ids),
        field(&fenced(content), has_ids),
    );
    let terms: Vec<&String> = tokens.iter().chain(ids.iter()).collect();
    let (mut matched, mut missing, mut occurrences) = (Vec::new(), Vec::new(), 0);
    for token in &terms {
        let count = hits(&body, token, &ids)?;
        if count > 0 {
            matched.push((*token).clone())
        } else {
            missing.push((*token).clone())
        }
        occurrences += count;
    }
    let match_ratio = matched.len() as f64 / terms.len() as f64;
    let (topic_in_heading, topic_in_code) = (
        any_hit(&headings, &terms, &ids)?,
        any_hit(&code, &terms, &ids)?,
    );
    let depth_signal = occurrences >= 3 || topic_in_heading || topic_in_code;
    let covered = if terms.len() == 1 {
        depth_signal
    } else {
        match_ratio >= 0.5 && depth_signal
    };
    let ok = covered && ids.iter().all(|id| matched.contains(id));
    Ok(EvidenceCheck {
        ok,
        match_ratio,
        occurrences,
        matched_tokens: matched,
        missing_tokens: missing,
        topic_in_heading,
        topic_in_code,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(content: &str, topic: &str) -> EvidenceCheck {
        check_evidence(&u(content), topic).expect("check")
    }

    #[test]
    fn a_topic_of_meta_words_only_passes_by_default() {
        let c = check("anything", "");
        assert!(c.ok && c.match_ratio == 1.0 && c.occurrences == 0);
    }

    #[test]
    fn repeated_topic_words_pass_and_a_single_mention_does_not() {
        let deep = check(
            "# Caching\nUse caching. Caching layers cache data.",
            "caching",
        );
        assert!(deep.ok && deep.topic_in_heading && deep.match_ratio == 1.0);
        let thin = check(
            "Intro text. The cache is mentioned once.",
            "cache middleware",
        );
        assert!(!thin.ok);
        assert_eq!(thin.matched_tokens, ["cache"]);
        assert_eq!(thin.missing_tokens, ["middleware"]);
    }

    #[test]
    fn link_targets_and_source_lines_are_not_evidence() {
        let c = check(
            "## Source: https://x.dev/hooks\n[Docs](https://x.dev/hooks) and https://x.dev/hooks",
            "hooks",
        );
        assert_eq!(c.match_ratio, 0.0);
    }

    #[test]
    fn identifiers_are_matched_verbatim_and_code_counts() {
        let c = check(
            "```ts\nqueryClient.invalidateQueries()\n```",
            "invalidateQueries",
        );
        assert!(c.topic_in_code && c.ok, "{c:?}");
        assert!(!check("invalidate queries", "invalidateQueries").ok);
    }
}
