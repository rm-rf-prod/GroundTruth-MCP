//! The topic-matching links of an llms.txt index (the index branch of src/tools/docs-report.ts).

use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U};
use gt_docs::fetcher::rank_index_links;
use gt_tools_audit::cat;
use gt_tools_audit::support::text::join;
use std::collections::HashMap;
use std::sync::LazyLock;
use url::Url;

static LINK: LazyLock<Rx> = LazyLock::new(|| fixed(r"\[([^\]]+)\]\(([^)\s]+)\)", ""));

/// An llms.txt index points at the answer without containing it: the links that match the topic (about 1 KB)
/// instead of the whole link dump.
pub fn topic_links(index: &U, topic: &str, base_url: &str) -> Result<U, String> {
    let mut titles: HashMap<String, U> = HashMap::new();
    for m in LINK.all(index) {
        let title = m.get(index, 1).unwrap_or(&[]).to_vec();
        let href = s16::string(m.get(index, 2).unwrap_or(&[]));
        let key = if href.starts_with('/') {
            match Url::parse(base_url).and_then(|b| b.join(&href)) {
                Ok(joined) => joined.to_string(),
                Err(_) => continue,
            }
        } else {
            href
        };
        titles.insert(key, title);
    }
    let ranked = rank_index_links(&s16::string(index), topic, Some(base_url), None)?;
    let lines: Vec<U> = ranked
        .iter()
        .map(|url| match titles.get(url) {
            Some(title) => cat!("- [", title.as_slice(), "](", url.as_str(), ")"),
            None => cat!("- [", url.as_str(), "](", url.as_str(), ")"),
        })
        .collect();
    Ok(join(&lines, "\n"))
}
