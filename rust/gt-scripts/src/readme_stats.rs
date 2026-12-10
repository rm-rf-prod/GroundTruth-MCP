//! scripts/lib/readme-stats.mjs: README badges, alt text and prose counts, and the derived
//! constants in src/constants.ts.

use crate::error::JsError;
use crate::fs_scan;
use crate::jsrepl::rep;
use crate::stat_source::{StatSource, Stats};
use gt_core::s16::{self, U, u};
use std::path::Path;

const TOOL_WORDS: [&str; 11] = [
    "Zero", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten",
];

/// Applies one `replace` per row: pattern source, flags, replacement.
fn apply_all(text: &[u16], rows: &[(&str, &str, String)]) -> U {
    rows.iter().fold(text.to_vec(), |t, (src, flags, to)| {
        rep(&t, src, flags, &u(to))
    })
}

fn readme_rows(stats: &Stats) -> Result<Vec<(&'static str, &'static str, String)>, JsError> {
    let lib = stats.library_badge_size;
    let (pat, tools, cats) = (stats.pattern_count, stats.tool_count, stats.category_count);
    let tests = s16::string(&stats.text("testCount")?);
    let word = TOOL_WORDS
        .get(tools)
        .map_or_else(|| tools.to_string(), |w| (*w).to_owned());
    Ok(vec![
        (
            r#"https:\/\/img\.shields\.io\/badge\/libraries-[^"']+-teal"#,
            "g",
            format!("https://img.shields.io/badge/libraries-{lib}%2B-teal"),
        ),
        (
            r#"https:\/\/img\.shields\.io\/badge\/audit_patterns-[^"']+-red"#,
            "g",
            format!("https://img.shields.io/badge/audit_patterns-{pat}%2B-red"),
        ),
        (
            r"https:\/\/img\.shields\.io\/badge\/tests-\d+-brightgreen",
            "g",
            format!("https://img.shields.io/badge/tests-{tests}-brightgreen"),
        ),
        (
            r#"alt="\d+\+ libraries""#,
            "g",
            format!("alt=\"{lib}+ libraries\""),
        ),
        (
            r#"alt="\d+\+ audit patterns""#,
            "g",
            format!("alt=\"{pat}+ audit patterns\""),
        ),
        (r#"alt="\d+ tests""#, "g", format!("alt=\"{tests} tests\"")),
        (
            r"^(Zero|One|Two|Three|Four|Five|Six|Seven|Eight|Nine|Ten|\d+) tools\.",
            "m",
            format!("{word} tools."),
        ),
        (
            r"\| \d+ specialized tools \|",
            "",
            format!("| {tools} specialized tools |"),
        ),
        (
            r"https:\/\/img\.shields\.io\/badge\/tools-\d+-blue",
            "g",
            format!("https://img.shields.io/badge/tools-{tools}-blue"),
        ),
        (r#"alt="\d+ tools""#, "g", format!("alt=\"{tools} tools\"")),
        (r"\b\d+\+\s+patterns\b", "g", format!("{pat}+ patterns")),
        (
            r"\ball\s+\d+\+\s+patterns\b",
            "g",
            format!("all {pat}+ patterns"),
        ),
        (r"\b\d+\+\s+libraries\b", "g", format!("{lib}+ libraries")),
        (
            r"Coverage is \d+\+ libraries",
            "",
            format!("Coverage is {lib}+ libraries"),
        ),
        (r"\b\d+\+\s+curated\b", "g", format!("{lib}+ curated")),
        (
            r"all \d+ categories\b",
            "g",
            format!("all {cats} categories"),
        ),
        (
            r"\d+ categories, file:line",
            "g",
            format!("{cats} categories, file:line"),
        ),
        (
            r"\d+ tests across \d+ files",
            "",
            format!("{tests} tests across {} files", stats.test_file_count),
        ),
    ])
}

/// Rewrite README badges, alt text and prose counts from live stats.
pub fn update_readme(root: &Path, stats: &Stats) -> Result<(), JsError> {
    let readme = fs_scan::read(root, "README.md")?;
    let out = apply_all(&u(&readme), &readme_rows(stats)?);
    fs_scan::write(root, "README.md", &s16::string(&out))
}

/// Keep REGISTRY_BADGE_SIZE and TOOL_COUNT in constants.ts in sync: both are derived values.
pub fn update_constants(root: &Path, stats: &Stats) -> Result<(), JsError> {
    let current = fs_scan::read(root, "src/constants.ts")?;
    let rows = [
        (
            r"REGISTRY_BADGE_SIZE\s*=\s*\d+",
            "",
            format!("REGISTRY_BADGE_SIZE = {}", stats.library_badge_size),
        ),
        (
            r"TOOL_COUNT\s*=\s*\d+",
            "",
            format!("TOOL_COUNT = {}", stats.tool_count),
        ),
    ];
    let updated = s16::string(&apply_all(&u(&current), &rows));
    if updated != current {
        fs_scan::write(root, "src/constants.ts", &updated)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "readme_stats_tests.rs"]
mod tests;
