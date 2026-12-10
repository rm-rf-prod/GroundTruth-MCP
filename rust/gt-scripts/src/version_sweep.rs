//! scripts/lib/version-sweep.mjs: rewrite stale version strings across the repo when invoked via
//! `npm version`. Strict patterns only, never a substring replace, which broke CIDR comments
//! like 172.16.0.0/12.

use crate::error::JsError;
use crate::{fs_scan, jsrepl};
use gt_core::rx::{self, Rx};
use gt_core::s16::{self, u};
use std::path::Path;

/// Dependency manifests hold OTHER packages' versions ("ws@>=8.0.0", "file-entry-cache@8.0.0"),
/// which the @ and = patterns would rewrite.
const SKIP_FILES: [&str; 5] = [
    "pnpm-lock.yaml",
    "pnpm-workspace.yaml",
    "package-lock.json",
    "yarn.lock",
    "CHANGELOG.md",
];

fn skipped(rel: &str) -> bool {
    SKIP_FILES
        .iter()
        .any(|n| rel == *n || rel.ends_with(&format!("/{n}")))
}

/// Matches v1.2.3 (v prefix), "1.2.3" (quoted), `1.2.3` (backtick), @1.2.3 (npm pin), =1.2.3 (cli flag).
fn rules(old: &str, new: &str) -> Result<Vec<(Rx, Vec<u16>)>, JsError> {
    let escaped = s16::string(&rx::escape(&u(old)));
    let specs = [
        (format!("v{escaped}\\b"), format!("v{new}")),
        (format!("\"{escaped}\""), format!("\"{new}\"")),
        (format!("`{escaped}`"), format!("`{new}`")),
        (format!("@{escaped}\\b"), format!("@{new}")),
        (format!("={escaped}\\b"), format!("={new}")),
    ];
    specs
        .into_iter()
        .map(|(pattern, to)| {
            let re = Rx::try_new(&pattern, "g")
                .map_err(|e| JsError::syntax_error(e.trim_start_matches("SyntaxError: ")))?;
            Ok((re, u(&to)))
        })
        .collect()
}

/// Returns how many files changed.
pub fn sweep_versions(root: &Path, old: Option<&str>, new: Option<&str>) -> Result<usize, JsError> {
    let (Some(old), Some(new)) = (old.filter(|v| !v.is_empty()), new.filter(|v| !v.is_empty()))
    else {
        return Ok(0);
    };
    if old == new {
        return Ok(0);
    }
    let rules = rules(old, new)?;
    let mut files = Vec::new();
    fs_scan::find_source_files(root, ".", &mut files)?;
    let mut swept = 0;
    for rel in files.iter().filter(|f| !skipped(f)) {
        let before = fs_scan::read(root, rel)?;
        let after = rules.iter().fold(u(&before), |t, (re, to)| {
            jsrepl::replace_rx(&t, re, true, to)
        });
        let after = s16::string(&after);
        if after != before {
            fs_scan::write(root, rel, &after)?;
            swept += 1;
        }
    }
    Ok(swept)
}

#[cfg(test)]
#[path = "version_sweep_tests.rs"]
mod tests;
