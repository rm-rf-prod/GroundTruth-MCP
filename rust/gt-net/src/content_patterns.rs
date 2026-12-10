//! The regular expressions of `content_guards`, built once.

use gt_core::rx::{Rx, fixed};
use std::sync::LazyLock;

fn rxs(sources: &[&str], flags: &str) -> Vec<Rx> {
    sources.iter().map(|source| fixed(source, flags)).collect()
}

pub(crate) fn any(list: &[Rx], text: &[u16]) -> bool {
    list.iter().any(|rx| rx.test(text))
}

pub(crate) struct Patterns {
    pub(crate) blob: Vec<Rx>,
    pub(crate) touch_icon: Rx,
    pub(crate) touch_link: Rx,
    pub(crate) class_long: Rx,
    pub(crate) data_js: Rx,
    pub(crate) next_static: Rx,
    pub(crate) warning: Rx,
    pub(crate) heading_404: Rx,
    pub(crate) body_404: Rx,
    pub(crate) weak_404: Rx,
    pub(crate) heading_weak: Rx,
    pub(crate) login: Vec<Rx>,
    pub(crate) challenge: Vec<Rx>,
    pub(crate) rate_limit: Vec<Rx>,
    pub(crate) fence: Rx,
    pub(crate) marketing: Vec<Rx>,
    pub(crate) spa_root: Vec<Rx>,
    pub(crate) loading: Rx,
    pub(crate) enable_js: Rx,
    pub(crate) tag: Rx,
    pub(crate) spaces: Rx,
}

pub(crate) static P: LazyLock<Patterns> = LazyLock::new(|| Patterns {
    blob: rxs(
        &[
            r"<!DOCTYPE\s+html",
            r#"<meta\s[^>]*charSet="#,
            r#"<link\s[^>]*rel="preload""#,
            r#"<script[\s>]"#,
            r#"id="___gatsby""#,
            r#"data-react-helmet="true""#,
            r#"<div\s+id="(root|app|__next)"[^>]*>\s*<\/div>"#,
        ],
        "i",
    ),
    touch_icon: fixed("apple-touch-icon", "gi"),
    touch_link: fixed(r#"<link\s[^>]*rel="apple-touch-icon""#, "i"),
    class_long: fixed(r#"class="[^"]{50,}""#, ""),
    data_js: fixed(r"\bdata:text\/javascript;base64,", ""),
    next_static: fixed(r"\b_next\/static\/", ""),
    warning: fixed(r"^Warning:\s*Target URL returned error\s*\d+", "im"),
    heading_404: fixed(
        r"^#{1,3}\s*(?:404|page not found|not found)\s*\.?\s*$",
        "im",
    ),
    body_404: fixed(
        r"(?:page|resource) (?:could not be found|not found|doesn.t exist)",
        "i",
    ),
    weak_404: fixed(
        r"page\s*not\s*found|404\s*not\s*found|oops!.*doesn.t\s*exist",
        "i",
    ),
    heading_weak: fixed(r"^#\s*(404|page not found|not found)", "im"),
    login: rxs(
        &[
            r"sign\s+in\s+to\s+continue",
            r"log\s+in\s+to\s+access",
            r"create\s+an\s+account",
            r"you\s+must\s+be\s+logged\s+in",
            r"authentication\s+required",
            r"subscribe\s+to\s+access",
            r"premium\s+content",
            r"members\s+only",
        ],
        "",
    ),
    challenge: rxs(
        &[
            r"checking\s+your\s+browser",
            r"just\s+a\s+moment",
            r"\bray\s+id\b",
            r"enable\s+javascript\s+and\s+cookies",
            r"attention\s+required",
            r"cf-browser-verification",
            r"challenge-platform",
            r"_cf_chl",
        ],
        "",
    ),
    rate_limit: rxs(
        &[
            r"rate\s+limit\s+exceeded",
            r"too\s+many\s+requests",
            r"\b429\b",
            r"please\s+try\s+again\s+later",
            r"slow\s+down",
            r"api\s+rate\s+limit",
            r"quota\s+exceeded",
        ],
        "",
    ),
    fence: fixed(r"```[\s\S]*?```", ""),
    marketing: rxs(
        &[
            r"start\s+(your\s+)?free\s+trial",
            r"book\s+a\s+demo",
            r"trusted\s+by",
            r"customer\s+stories",
            r"enterprise\s+plan",
            r"\bpricing\b",
        ],
        "",
    ),
    spa_root: rxs(
        &[
            r#"<div\s+id="root"\s*>\s*<\/div>"#,
            r#"<div\s+id="app"\s*>\s*<\/div>"#,
        ],
        "i",
    ),
    loading: fixed(r"loading\.\.\.", "i"),
    enable_js: fixed(r"please\s+enable\s+javascript", "i"),
    tag: fixed(r"<[^>]+>", "g"),
    spaces: fixed(r"\s+", "g"),
});
