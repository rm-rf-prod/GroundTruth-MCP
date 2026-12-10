//! scripts/update-changelog.mjs: prepend a `## [X.Y.Z] \u{2014} date` section to CHANGELOG.md from the
//! git commits since the previous tag. A hand-written section for the version always wins: it
//! would otherwise be shadowed by a generated duplicate, and create-release.mjs reads the FIRST
//! matching section for the GitHub release body.

use crate::env::{Env, Io, Res};
use crate::{fs_scan, jsrepl, package_json, proc};
use gt_core::rx::{self, Rx};
use gt_core::s16::{self, u};
use std::process::Stdio;

/// Commit subjects since the previous tag; empty when git is missing, fails or this is no repo.
fn commits(env: &Env) -> Vec<String> {
    let at =
        |args: &[&str], stderr| proc::capture("git", args, &env.root, env.path.as_ref(), stderr);
    let describe = at(&["describe", "--tags", "--abbrev=0", "HEAD"], Stdio::null());
    let tag = describe
        .filter(|r| r.success)
        .map_or_else(String::new, |r| {
            s16::string(s16::trim(&u(&String::from_utf8_lossy(&r.stdout))))
        });
    let range = if tag.is_empty() {
        "HEAD".to_owned()
    } else {
        format!("{tag}..HEAD")
    };
    let log = at(
        &[
            "log",
            "--oneline",
            "--no-merges",
            "--end-of-options",
            &range,
        ],
        Stdio::inherit(),
    );
    let Some(log) = log.filter(|r| r.success) else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&log.stdout);
    let hash = rx::fixed(r"^[a-f0-9]+ ", "");
    s16::string(s16::trim(&u(&text)))
        .split('\n')
        .map(|line| s16::string(s16::trim(&jsrepl::replace_rx(&u(line), &hash, false, &[]))))
        .filter(|l| !l.is_empty())
        .collect()
}

pub fn run(env: &Env, io: &mut Io) -> Res<()> {
    let version = match &env.new_version {
        Some(v) => v.clone(),
        None => package_json::require_string(package_json::version_value(&env.root)?.as_ref())?,
    };
    let existing = u(&fs_scan::read(&env.root, "CHANGELOG.md")?);
    let escaped = s16::string(&rx::escape(&u(&version)));
    let hand_written = Rx::try_new(&format!(r"^## \[{escaped}\]"), "m")
        .map_err(|e| crate::error::JsError::syntax_error(e.trim_start_matches("SyntaxError: ")))?;
    if hand_written.test(&existing) {
        io.log(&format!(
            "changelog: section for v{version} already written by hand \u{2014} left untouched"
        ));
        return Ok(());
    }
    let list = commits(env);
    let bullets = if list.is_empty() {
        "- See diff for changes.".to_owned()
    } else {
        list.iter()
            .map(|c| format!("- {c}"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let section = format!(
        "## [{version}] \u{2014} {}\n\n{bullets}\n\n---\n\n",
        env.today
    );
    // Insert after the "# Changelog" header line
    let updated = jsrepl::rep(
        &existing,
        r"^(# Changelog\n+)",
        "",
        &u(&format!("$1{section}")),
    );
    fs_scan::write(&env.root, "CHANGELOG.md", &s16::string(&updated))?;
    io.log(&format!("changelog: prepended section for v{version}"));
    Ok(())
}

#[cfg(test)]
#[path = "update_changelog_tests.rs"]
mod tests;
