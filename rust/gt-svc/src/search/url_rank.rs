//! `src/services/search/url-rank.ts`: which hosts count as authoritative, how raw engine HTML is mined for
//! candidate URLs, and how candidates are scored for documentation relevance.

use crate::util::hostname;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, u};
use gt_docs::js_uri::decode_uri_component;
use std::sync::LazyLock;

const AUTHORITATIVE_DOMAINS: &str = "developer.mozilla.org|web.dev|owasp.org|cheatsheetseries.owasp.org|w3.org|webkit.org|whatwg.org|tc39.es|v8.dev|nodejs.org|docs.github.com|webaim.org|www.typescriptlang.org|vitest.dev|playwright.dev|jestjs.io|docs.astro.build|svelte.dev|vuejs.org|reactnative.dev|react.dev|nextjs.org|tailwindcss.com|orm.drizzle.team|supabase.com|vercel.com|docs.nestjs.com|fastapi.tiangolo.com|docs.python.org|doc.rust-lang.org|go.dev|kotlinlang.org|docs.flutter.dev|angular.dev|tanstack.com|hono.dev|elysiajs.com|zod.dev|prisma.io|stripe.com|clerk.com|authjs.dev|docs.expo.dev|firebase.google.com|ai.google.dev|platform.openai.com|docs.anthropic.com|sdk.vercel.ai|docs.deno.com|bun.sh|docs.sentry.io|turbo.build|biomejs.dev|docs.docker.com|kubernetes.io|docs.github.com|vite.dev|redis.io|www.postgresql.org|www.mongodb.com|developer.chrome.com|schema.org|developers.google.com|css-tricks.com|smashingmagazine.com|www.w3schools.com|learn.microsoft.com|docs.aws.amazon.com|cloud.google.com|docs.cloudflare.com|graphql.org|grpc.io|opentelemetry.io|www.elastic.co|helm.sh|prometheus.io|grafana.com|llmstxt.org|docs.pydantic.dev|docs.rs|crates.io|pkg.go.dev|hex.pm|hexdocs.pm|pub.dev|pypi.org|rubygems.org|packagist.org|nuget.org|mvnrepository.com|expressjs.com|fastify.dev|elixir-lang.org|www.rust-lang.org|kotlinlang.org|www.scala-lang.org|typst.app|daisyui.com|ui.shadcn.com|headlessui.com|mantine.dev|ant.design|mui.com|chakra-ui.com|www.radix-ui.com|ariakit.org";

struct Patterns {
    authoritative: Rx,
    href: Rx,
    uddg: Rx,
    amp: Rx,
    tail: Rx,
    files: Rx,
    files_and_media: Rx,
    ddg_files: Rx,
    docs_href: Rx,
    spaces: Rx,
    scores: Vec<(Rx, i64)>,
}

static P: LazyLock<Patterns> = LazyLock::new(|| {
    Patterns {
        // The dots stay unescaped, as in the original: they match any character.
        authoritative: fixed(&format!(r#"https?:\/\/(?:{AUTHORITATIVE_DOMAINS})[^"<\s]*"#), "g"),
        href: fixed(r#"href="(https?:\/\/[^"]+)""#, "g"),
        uddg: fixed(r#"uddg=(https?[^&"]+)"#, "g"),
        amp: fixed("&amp;", "g"),
        tail: fixed(r#"['">\s].*$"#, ""),
        files: fixed(r"\.(pdf|zip|tar|gz|exe|dmg|pkg|deb|rpm)$", "i"),
        files_and_media: fixed(r"\.(png|jpg|jpeg|gif|svg|ico|webp)$", "i"),
        ddg_files: fixed(r"\.(pdf|zip|tar|gz|exe|dmg|png|jpg|jpeg|gif|svg|ico|webp)$", "i"),
        docs_href: fixed(r"\/docs?\/|\/guide|\/api\/|\/reference|\/learn|\/tutorial|\/getting-started", "i"),
        spaces: fixed(r"\s+", ""),
        scores: [
            (r"\/docs?\/", 10),
            (r"\/api\/", 10),
            (r"\/guide", 8),
            (r"\/reference", 8),
            (r"\/learn", 6),
            (r"\/tutorial", 6),
            (r"\/getting[-_]started", 7),
            (r"readthedocs\.(io|org)", 8),
            (r"github\.io", 3),
            (r"stackoverflow\.com", -5),
            (r"reddit\.com", -8),
            (r"medium\.com", -8),
            (r"youtube\.com", -10),
            (r"(dev\.to|hashnode\.(dev|com)|dzone\.com|tutorialspoint\.com|geeksforgeeks\.org|javatpoint\.com|blog\.logrocket\.com)", -12),
        ]
        .into_iter()
        .map(|(pattern, points)| (fixed(pattern, "i"), points))
        .collect(),
    }
});

fn test(re: &Rx, text: &str) -> bool {
    re.test(&u(text))
}

fn contains_any(host: &str, parts: &[&str]) -> bool {
    parts.iter().any(|part| host.contains(part))
}

/// `extractHrefUrls`: URLs from anchor href attributes (the standard result-page format), at most 8.
pub fn extract_href_urls(html: &str) -> Vec<String> {
    let text = u(html);
    let mut urls: Vec<String> = Vec::new();
    for found in P.href.all(&text) {
        if urls.len() >= 8 {
            break;
        }
        let Some(raw) = found.get(&text, 1) else {
            continue;
        };
        let url = s16::string(&P.amp.replace_all_lit(raw, &u("&")));
        if url.is_empty() {
            continue;
        }
        let Some(host) = hostname(&url) else { continue };
        let engine = contains_any(&host, &["google.", "bing.", "duckduckgo.", "yahoo.", "yandex."]);
        if engine || test(&P.files, &url) || test(&P.files_and_media, &url) {
            continue;
        }
        if !urls.contains(&url) {
            urls.push(url);
        }
    }
    urls
}

/// `extractUrlsFromHtml`: authoritative hosts first, then documentation-looking hrefs, then any href; at most 5.
pub fn extract_urls_from_html(html: &str) -> Vec<String> {
    let text = u(html);
    let mut urls: Vec<String> = Vec::new();
    for found in P.authoritative.all(&text) {
        if urls.len() >= 5 {
            break;
        }
        let url = s16::string(&P.tail.replace_first(&text[found.start()..found.end()], |_| Vec::new()));
        if !url.is_empty() && !urls.contains(&url) {
            urls.push(url);
        }
    }
    if urls.len() < 3 {
        let hrefs = extract_href_urls(html);
        for url in &hrefs {
            if urls.len() >= 5 {
                break;
            }
            if !urls.contains(url) && test(&P.docs_href, url) {
                urls.push(url.clone());
            }
        }
        for url in &hrefs {
            if urls.len() >= 5 {
                break;
            }
            if !urls.contains(url) {
                urls.push(url.clone());
            }
        }
    }
    urls
}

/// `extractDDGUrls`: the destinations behind DuckDuckGo's `uddg=` redirect wrappers, at most 8.
pub fn extract_ddg_urls(html: &str) -> Vec<String> {
    let text = u(html);
    let mut urls: Vec<String> = Vec::new();
    for found in P.uddg.all(&text) {
        if urls.len() >= 8 {
            break;
        }
        let Some(encoded) = found.get(&text, 1) else {
            continue;
        };
        let Some(decoded) = decode_uri_component(encoded) else {
            continue;
        };
        let url = s16::string(&decoded);
        let Some(host) = hostname(&url) else { continue };
        if contains_any(&host, &["duckduckgo.", "google.", "bing."]) || test(&P.ddg_files, &url) {
            continue;
        }
        if !urls.contains(&url) {
            urls.push(url);
        }
    }
    urls
}

/// `isAuthoritativeUrl`: the hostname is on the curated list of official docs and standards bodies.
pub fn is_authoritative_url(url: &str) -> bool {
    let Some(host) = hostname(url) else {
        return false;
    };
    AUTHORITATIVE_DOMAINS.split('|').any(|d| host == d || host.ends_with(&format!(".{d}")))
}

/// `scoreDocUrl`: documentation relevance of a URL for a query; higher is better.
pub fn score_doc_url(url: &str, query: &str) -> f64 {
    let lower = s16::lower(&u(url));
    let mut score = 0_i64;
    if is_authoritative_url(url) {
        score += 20;
    }
    for (re, points) in &P.scores {
        if re.test(&lower) {
            score += points;
        }
    }
    // Capped so slug keyword-stuffing cannot outweigh the authority signal.
    let lowered_query = s16::lower(&u(query));
    let bonus = P
        .spaces
        .split(&lowered_query)
        .into_iter()
        .filter(|word| word.len() > 2)
        .filter(|word| lower.windows(word.len()).any(|at| at == *word))
        .count();
    score += (bonus * 5).min(15) as i64;
    score as f64
}
