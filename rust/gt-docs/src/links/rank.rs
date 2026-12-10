//! The link half of `src/services/links.ts`: extracting, ranking and guessing page URLs.

use super::topic_link_scorer;
use crate::github_url::is_github_host;
use crate::url_join::join_doc_path;
use gt_core::jsnum::to_number;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, u};
use gt_sources::default_url_patterns;
use std::sync::LazyLock;
use url::Url;

struct Patterns {
    legacy: Rx,
    v_major: Rx,
    link: Rx,
    blob: Rx,
    spaces: Rx,
    not_hyphen_slug: Rx,
    not_slash_slug: Rx,
}

static P: LazyLock<Patterns> = LazyLock::new(|| Patterns {
    legacy: fixed(
        r"\/(?:v?\d+(?:\.x|\.\d+)?|legacy|previous|old|archive)(?:\/|$)",
        "i",
    ),
    v_major: fixed(r"\/v(\d+)(?:\.x|\.\d+)?(?:\/|$)", "i"),
    link: fixed(r"\[([^\]]+)\]\((https?:\/\/[^)]+|\/[^)]+)\)", "g"),
    blob: fixed(r"^https:\/\/github\.com\/([^/]+\/[^/]+)\/blob\/", ""),
    spaces: fixed(r"\s+", "g"),
    not_hyphen_slug: fixed(r"[^a-z0-9-]", "g"),
    not_slash_slug: fixed(r"[^a-z0-9/]", "g"),
});

/// A link of a page: its target and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub url: String,
    pub text: String,
}

/// A link with its topic score.
#[derive(Debug, Clone, PartialEq)]
pub struct ScoredLink {
    pub url: String,
    pub text: String,
    pub score: f64,
}

/// `extractInternalLinks`: the markdown links of `content` on the origin of `base_url`, resolved and deduplicated.
pub fn extract_internal_links(content: &str, base_url: &str) -> Vec<Link> {
    let Ok(base) = Url::parse(base_url) else {
        return Vec::new();
    };
    let origin = base.origin().ascii_serialization();
    let (p, text) = (&*P, u(content));
    let mut seen: Vec<String> = Vec::new();
    let mut links = Vec::new();
    for m in p.link.all(&text) {
        let (label, raw) = (
            m.get(&text, 1).unwrap_or(&[]),
            m.get(&text, 2).unwrap_or(&[]),
        );
        let Ok(resolved) = Url::options()
            .base_url(Some(&base))
            .parse(&s16::string(raw))
        else {
            continue;
        };
        let resolved = resolved.to_string();
        if !resolved.starts_with(&origin) {
            continue;
        }
        // GitHub's file page is navigation chrome around the content; the raw file is the content.
        let units = u(&resolved);
        let resolved = s16::string(&p.blob.replace_first(&units, |g| {
            [
                u("https://raw.githubusercontent.com/"),
                g.get(&units, 1).unwrap_or(&[]).to_vec(),
                u("/"),
            ]
            .concat()
        }));
        if seen.contains(&resolved) {
            continue;
        }
        seen.push(resolved.clone());
        links.push(Link {
            url: resolved,
            text: s16::string(label),
        });
    }
    links
}

/// The major of a `/vN/` path segment; NaN when the URL has none.
fn major_of(url: &str) -> f64 {
    let text = u(url);
    P.v_major
        .find(&text, 0)
        .and_then(|m| m.get(&text, 1).map(s16::string))
        .map_or(f64::NAN, |digits| to_number(&digits))
}

/// `rankLinksForTopic`: the links that match the topic, best first. Archived version trees (.../2.x/..., /v1/,
/// /legacy/) must not outrank the current docs, which sites serve at the unversioned canonical path.
pub fn rank_links_for_topic(links: &[Link], topic: &str) -> Result<Vec<ScoredLink>, String> {
    let Some(scorer) = topic_link_scorer(topic).filter(|_| !links.is_empty()) else {
        return Ok(Vec::new());
    };
    // With two or more /vN/ trees listed (prisma.io /orm/v6/ and /orm/v7/), the newest is the current docs; a
    // lone versioned tree is still an archive.
    let mut majors: Vec<f64> = Vec::new();
    for major in links
        .iter()
        .map(|l| major_of(&l.url))
        .filter(|n| !n.is_nan())
    {
        if !majors.contains(&major) {
            majors.push(major);
        }
    }
    let current =
        (majors.len() >= 2).then(|| majors.iter().copied().fold(f64::NEG_INFINITY, f64::max));
    let mut scored = Vec::new();
    for link in links {
        let mut score = scorer.score(&link.text, &link.url)?;
        let is_current = current.is_some_and(|c| major_of(&link.url) == c);
        if P.legacy.test(&u(&link.url)) && !is_current {
            score -= 5.0;
        }
        if score > 0.0 {
            scored.push(ScoredLink {
                url: link.url.clone(),
                text: link.text.clone(),
                score,
            });
        }
    }
    scored.sort_by(|a, b| b.score.total_cmp(&a.score));
    Ok(scored)
}

fn slug(topic: &str, separator: &str, unwanted: &Rx) -> String {
    let spaced = P
        .spaces
        .replace_all_lit(&s16::lower(&u(topic)), &u(separator));
    s16::string(&unwanted.replace_all_lit(&spaced, &[]))
}

/// `buildTopicUrls`: guessed page URLs for a topic under a docs site, from the library's own URL patterns then
/// the default ones.
pub fn build_topic_urls(
    docs_url: &str,
    topic: &str,
    url_patterns: Option<&[String]>,
) -> Vec<String> {
    if Url::parse(docs_url).is_err() {
        return Vec::new();
    }
    // Doc-site paths (/docs/{slug}) never exist under a repo URL; repo files live under /blob/<ref>/.
    if is_github_host(docs_url) {
        return Vec::new();
    }
    let slugs = [
        slug(topic, "-", &P.not_hyphen_slug),
        slug(topic, "/", &P.not_slash_slug),
    ];
    let mut patterns: Vec<&String> = Vec::new();
    for pattern in url_patterns
        .unwrap_or_default()
        .iter()
        .chain(default_url_patterns())
    {
        if !patterns.contains(&pattern) {
            patterns.push(pattern);
        }
    }
    let mut urls: Vec<String> = Vec::new();
    for pattern in patterns {
        for slug in &slugs {
            // joinDocPath keeps the docs base segment for sub-path docs sites, which origin-only joining dropped.
            for url in join_doc_path(docs_url, &pattern.replacen("{slug}", slug, 1)) {
                if !urls.contains(&url) {
                    urls.push(url);
                }
            }
        }
    }
    urls
}
