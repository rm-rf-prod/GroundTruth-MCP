//! The Rust port of `src/utils/html/`: thin wrappers over gt-core's html and regex modules (shared
//! with utils-rs). After changing a signature, run `rust-anything refresh`.

#![forbid(unsafe_code)]

use gt_core::{html_clean, html_links, html_main, s16};
use s16::u;

/// Port of `stripNoisyElements` (`src/utils/html/clean.ts:53`).
pub fn strip_noisy_elements(html: String) -> Result<serde_json::Value, String> {
    Ok(s16::out(&html_clean::strip_noisy_elements(&u(&html))?))
}

/// Port of `extractMainContent` (`src/utils/html/clean.ts:93`).
pub fn extract_main_content(html: String) -> Result<serde_json::Value, String> {
    Ok(s16::out(&html_main::extract_main_content(&u(&html))))
}

/// Port of `stripTags` (`src/utils/html/links.ts:5`).
pub fn strip_tags(html: String) -> Result<serde_json::Value, String> {
    Ok(s16::out(&html_links::strip_tags(&u(&html))))
}

/// Port of `normalizeHref` (`src/utils/html/links.ts:20`).
pub fn normalize_href(raw_href: String) -> Result<serde_json::Value, String> {
    Ok(s16::out(&html_links::normalize_href(&u(&raw_href))?))
}

/// Port of `isSafeHref` (`src/utils/html/links.ts:31`).
pub fn is_safe_href(normalized: String) -> Result<bool, String> {
    Ok(html_links::is_safe_href(&u(&normalized)))
}

/// Port of `convertTable` (`src/utils/html/table.ts:3`).
pub fn convert_table(table_html: String) -> Result<serde_json::Value, String> {
    Ok(s16::out(&html_links::convert_table(&u(&table_html))))
}
