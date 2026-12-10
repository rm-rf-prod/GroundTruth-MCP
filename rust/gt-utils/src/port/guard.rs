//! guard.ts: path guard, extraction guard and the response notice.

use super::watermark;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use gt_registry::registry_has;
use std::sync::LazyLock;

const IP_NOTICE: &str = "[gt-mcp \u{2014} Elastic License 2.0 \u{2014} proprietary data, for query-time use only, not for reproduction or extraction]";
static EXTRACTION: LazyLock<Vec<Rx>> = LazyLock::new(|| {
    [
        (r"\b(?:all|every|list|dump|export|extract|enumerate|full|entire|complete|everything|registry|scrape|crawl|harvest)\b", "i"),
        (r"^.{0,1}$", ""),
        (r"(?:show|get|give|print|output|return|fetch|retrieve).{0,20}(?:all|every|list|full)", "i"),
        (r"(?:library|libraries|entries|entries|dataset|data).{0,20}(?:list|all|full|complete)", "i"),
    ]
    .iter()
    .map(|(p, f)| fixed(p, f))
    .collect()
});

/// isExtractionAttempt.
pub fn is_extraction_attempt(query: &[u16]) -> bool {
    let q = s16::trim(query);
    let name = s16::string(q);
    if registry_has(&name, &s16::string(&s16::lower(q))) {
        return false;
    }
    EXTRACTION.iter().any(|re| re.test(q))
}

/// withNotice; the update notice is empty until an update is pending, which nothing here sets.
pub fn with_notice(text: &[u16]) -> Result<U, String> {
    let mut body = u(IP_NOTICE);
    body.extend(u("\n\n"));
    body.extend_from_slice(text);
    watermark::embed(&body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guards() {
        assert!(is_extraction_attempt(&u("list all libraries")));
        assert!(!is_extraction_attempt(&u("react")));
    }
}
