//! Splitting a query into name-like words (src/services/intent/library-detect.ts).

use gt_core::rx::{Rx, fixed};
use gt_core::s16::U;
use std::sync::LazyLock;

static SEPARATORS: LazyLock<Rx> = LazyLock::new(|| fixed(r#"[\s,;!?()[\]{}<>|"`]+"#, ""));
static EDGES: LazyLock<Rx> = LazyLock::new(|| fixed(r"^[^\w@#+.]+|[^\w#+]+$", ""));

/// tokenize: splits on whitespace and bracket or quote punctuation, keeps ".", "-", "/", "@",
/// "#" and "+" inside names, drops tokens of 0 or more than 60 code units.
pub fn tokenize(text: &[u16]) -> Vec<U> {
    SEPARATORS
        .split(text)
        .into_iter()
        .map(|t| EDGES.replace_all_lit(t, &[]))
        .filter(|t| !t.is_empty() && t.len() <= 60)
        .collect()
}
