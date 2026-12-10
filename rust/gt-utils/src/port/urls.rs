//! url-join.ts and url-host.ts. WHATWG URL parsing through the url crate.

use gt_core::rx::{Rx, fixed};
use gt_core::s16::{string, u};
use std::sync::LazyLock;
use url::Url;

static SCHEME: LazyLock<Rx> = LazyLock::new(|| fixed(r"^[a-z][a-z\d+.-]*:\/\/", "i"));
static SCP: LazyLock<Rx> = LazyLock::new(|| fixed(r"^[^@/\s]+@([^:/\s]+):", ""));

const GENERIC: [&str; 14] = [
    "docs",
    "doc",
    "documentation",
    "guide",
    "guides",
    "en",
    "latest",
    "stable",
    "reference",
    "api",
    "learn",
    "manual",
    "help",
    "handbook",
];

/// isHostOrSubdomain.
pub fn is_host_or_subdomain(url: &str, host: &str) -> bool {
    let t = u(url);
    let full = if SCHEME.test(&t) {
        url.to_owned()
    } else {
        let fixed = SCP.replace_first(&t, |m| {
            let mut v = m.get(&t, 1).unwrap_or(&[]).to_vec();
            v.push(u16::from(b'/'));
            v
        });
        format!("https://{}", string(&fixed))
    };
    let Ok(parsed) = Url::parse(&full) else {
        return false;
    };
    let h = parsed.host_str().unwrap_or("").to_lowercase();
    h == host || h.ends_with(&format!(".{host}"))
}

/// docsBaseSegment.
pub fn docs_base_segment(docs_url: &str) -> String {
    Url::parse(docs_url)
        .ok()
        .and_then(|p| {
            p.path()
                .split('/')
                .find(|s| !s.is_empty())
                .map(str::to_owned)
        })
        .unwrap_or_default()
}

fn origin(parsed: &Url) -> String {
    parsed.origin().ascii_serialization()
}

/// joinDocPath.
pub fn join_doc_path(docs_url: &str, path: &str) -> Vec<String> {
    if path.starts_with("http://") || path.starts_with("https://") {
        return vec![path.to_owned()];
    }
    let Ok(parsed) = Url::parse(docs_url) else {
        return vec![];
    };
    let origin = origin(&parsed);
    let rel = if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("/{path}")
    };
    let seg = docs_base_segment(docs_url);
    if seg.is_empty() || rel == format!("/{seg}") || rel.starts_with(&format!("/{seg}/")) {
        return vec![format!("{origin}{rel}")];
    }
    let origin_joined = format!("{origin}{rel}");
    let base_joined = format!("{origin}/{seg}{rel}");
    if GENERIC.contains(&seg.as_str()) {
        vec![origin_joined, base_joined]
    } else {
        vec![base_joined, origin_joined]
    }
}

/// joinDocPaths.
pub fn join_doc_paths(docs_url: &str, paths: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in paths {
        for url in join_doc_path(docs_url, p) {
            if !out.contains(&url) {
                out.push(url);
            }
        }
    }
    out
}
