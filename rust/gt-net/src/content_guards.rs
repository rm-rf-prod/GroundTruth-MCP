//! `src/services/content-guards.ts`: quality gates for fetched content. Upstreams answer 200 with error
//! shells, bot challenges, login walls and unrendered SPA markup; these detect that so garbage is never
//! cached or served as documentation. Lengths and slices are UTF-16, as in JS.

use crate::content_patterns::{P, any};
use gt_core::s16::{self, U};

fn has_fence(content: &[u16]) -> bool {
    s16::includes(content, "```")
}

fn lower_head(content: &[u16], n: usize) -> U {
    s16::lower(s16::head(content, n))
}

/// Real documentation: long and carries code. Challenge, rate-limit and loading shells are short and fence-free.
fn looks_like_docs(content: &[u16]) -> bool {
    content.len() >= 1500 && has_fence(content)
}

/// `isHtmlBlob`: an unprocessed HTML blob (a JS-rendered shell with no real content).
pub fn is_html_blob(content: &str) -> bool {
    html_blob(&s16::u(content))
}

fn html_blob(content: &[u16]) -> bool {
    if content.len() < 200 {
        return false;
    }
    let sample = s16::head(content, 5000);
    let p = &*P;
    let r = |i: usize| p.blob[i].test(sample);
    let icons = p.touch_icon.count_up_to(sample, 3) >= 3;
    let signals = [
        r(0),
        r(1),
        r(2),
        p.class_long.test(sample),
        p.data_js.test(sample),
        p.next_static.test(sample),
        r(3),
        r(4),
        r(5),
        p.touch_link.test(sample) && icons,
        r(6),
    ];
    signals.iter().filter(|s| **s).count() >= 3
}

/// `isErrorPage`: a 404 or error page returned as content.
pub fn is_error_page(content: &str) -> bool {
    error_page(&s16::u(content))
}

fn error_page(content: &[u16]) -> bool {
    let p = &*P;
    if p.warning.test(s16::head(content, 2000)) {
        return true;
    }
    if p.heading_404.test(content) && p.body_404.test(content) && !has_fence(content) {
        return true;
    }
    let sample = lower_head(content, 1500);
    (p.weak_404.test(&sample) && content.len() < 3000) || p.heading_weak.test(&sample)
}

/// `isLoginWall`.
pub fn is_login_wall(content: &str) -> bool {
    login_wall(&s16::u(content))
}

fn login_wall(content: &[u16]) -> bool {
    content.len() < 1000 && any(&P.login, &lower_head(content, 5000))
}

/// `isCloudflareChallenge`.
pub fn is_cloudflare_challenge(content: &str) -> bool {
    cloudflare(&s16::u(content))
}

fn cloudflare(content: &[u16]) -> bool {
    !looks_like_docs(content) && any(&P.challenge, &lower_head(content, 5000))
}

/// `isRateLimitPage`.
pub fn is_rate_limit_page(content: &str) -> bool {
    rate_limit(&s16::u(content))
}

fn rate_limit(content: &[u16]) -> bool {
    !looks_like_docs(content) && any(&P.rate_limit, &lower_head(content, 5000))
}

/// `isMarketingPage`: a landing page with no documentation.
pub fn is_marketing_page(content: &str) -> bool {
    marketing(&s16::u(content))
}

fn marketing(content: &[u16]) -> bool {
    if content.len() < 500 || P.fence.test(content) {
        return false;
    }
    let sample = lower_head(content, 5000);
    P.marketing.iter().filter(|rx| rx.test(&sample)).count() >= 2
}

/// `isEmptySPAShell`: an SPA shell that has not rendered any meaningful content.
pub fn is_empty_spa_shell(content: &str) -> bool {
    spa_shell(&s16::u(content))
}

fn spa_shell(content: &[u16]) -> bool {
    let p = &*P;
    let sample = s16::head(content, 5000);
    let lower = s16::lower(sample);
    let loading = (!looks_like_docs(content) && p.loading.test(&lower)) || p.enable_js.test(&lower);
    if any(&p.spa_root, sample) || loading {
        return true;
    }
    let text = p.tag.replace_all_lit(content, &s16::u(" "));
    let text = p.spaces.replace_all_lit(&text, &s16::u(" "));
    s16::trim(&text).len() < 100
}

type Check = (&'static str, fn(&[u16]) -> bool);

/// What `isGarbageContent` answers: whether to drop the content and why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Garbage {
    pub garbage: bool,
    pub reason: &'static str,
}

/// `isGarbageContent`: every check in priority order, the first hit wins.
pub fn is_garbage_content(content: &str) -> Garbage {
    let c = s16::u(content);
    let checks: [Check; 7] = [
        ("empty SPA shell", spa_shell),
        ("Cloudflare challenge", cloudflare),
        ("rate limit page", rate_limit),
        ("login wall", login_wall),
        ("error page", error_page),
        ("HTML blob", html_blob),
        ("marketing page", marketing),
    ];
    checks.iter().find(|(_, check)| check(&c)).map_or(
        Garbage {
            garbage: false,
            reason: "",
        },
        |(reason, _)| Garbage {
            garbage: true,
            reason,
        },
    )
}
