//! The URLs of a table file: every http(s) address in it that is not a placeholder or a local host.

use gt_core::rx;
use gt_core::s16::{self, U};
use std::collections::HashSet;

const SKIPPED_HOSTS: [&str; 3] = ["example.com", "localhost", "127.0.0.1"];

fn is_skipped_host(url: &str) -> bool {
    let Ok(parsed) = url::Url::parse(url) else {
        return false;
    };
    let host = parsed.host_str().unwrap_or("");
    SKIPPED_HOSTS
        .iter()
        .any(|s| host == *s || host.ends_with(&format!(".{s}")))
}

/// Every http(s) URL in a table file that is a real address, once each, in order of appearance.
pub fn extract_urls(content: &[u16]) -> Vec<String> {
    let re = rx::fixed(r#"https?:\/\/[^\s"',)}\]]+"#, "g");
    let mut seen: HashSet<U> = HashSet::new();
    re.all(content)
        .iter()
        .map(|m| content[m.start()..m.end()].to_vec())
        .filter(|m| seen.insert(m.clone()))
        .map(|m| s16::string(&m))
        .filter(|url| {
            !url.contains('{')
                && !is_skipped_host(url)
                && !url.ends_with('.')
                && !url.ends_with(',')
        })
        .collect()
}
