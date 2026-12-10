//! The fixed hosts the search and resolution functions talk to. The live values are the real ones; tests build their own
//! that point at a stub on 127.0.0.1.

use gt_docs::github::{GitHubApi, live as live_github};
use std::sync::{Arc, LazyLock};

/// Base URLs without a trailing slash.
#[derive(Clone)]
pub struct Hosts {
    /// `https://developer.mozilla.org`: the search API and the pages it lists.
    pub mdn: String,
    /// `https://crates.io` and `https://pkg.go.dev`: the registries of library resolution.
    pub crates: String,
    pub go: String,
    pub ddg_api: String,
    pub ddg_html: String,
    pub ddg_lite: String,
    pub mojeek: String,
    /// The SearXNG instances, in rotation order.
    pub searxng: Vec<String>,
    /// GitHub, npm, PyPI and DevDocs, shared with the documentation fetchers.
    pub docs: gt_docs::hosts::Hosts,
    pub github: Arc<GitHubApi>,
}

static LIVE: LazyLock<Hosts> = LazyLock::new(|| Hosts {
    mdn: "https://developer.mozilla.org".to_string(),
    crates: "https://crates.io".to_string(), // recorded-literal: the original spells this host inside its crates.io URL templates; the base stays apart so tests can point it at a stub
    go: "https://pkg.go.dev".to_string(),
    ddg_api: "https://api.duckduckgo.com".to_string(),
    ddg_html: "https://html.duckduckgo.com".to_string(),
    ddg_lite: "https://lite.duckduckgo.com".to_string(),
    mojeek: "https://www.mojeek.com".to_string(),
    searxng: ["https://paulgo.io", "https://priv.au", "https://opnxng.com", "https://baresearch.org"].map(str::to_string).to_vec(),
    docs: gt_docs::hosts::Hosts::live(),
    github: live_github(),
});

impl Hosts {
    pub fn live() -> &'static Hosts {
        &LIVE
    }

    /// Every search host under `base` (a stub), the documentation hosts as given.
    #[cfg(any(test, feature = "test-support"))]
    pub fn at(base: &str, docs: gt_docs::hosts::Hosts) -> Hosts {
        Hosts {
            mdn: base.to_string(),
            crates: format!("{base}/crates"),
            go: format!("{base}/go"),
            ddg_api: format!("{base}/ddg-api"),
            ddg_html: format!("{base}/ddg-html"),
            ddg_lite: format!("{base}/ddg-lite"),
            mojeek: format!("{base}/mojeek"),
            searxng: vec![format!("{base}/searx-a"), format!("{base}/searx-b")],
            github: GitHubApi::new(&docs),
            docs,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_live_hosts_are_the_ones_the_original_hard_codes() {
        let hosts = Hosts::live();
        assert_eq!(hosts.mdn, "https://developer.mozilla.org");
        assert_eq!(hosts.searxng.len(), 4);
        assert_eq!(hosts.docs.npm, "https://registry.npmjs.org");
    }
}
