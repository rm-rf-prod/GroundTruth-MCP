//! scripts/create-release.mjs: create a GitHub release for the current package version, with the
//! notes taken from that version's CHANGELOG.md section and passed to `gh release create`.
//! Called by `npm version X.Y.Z` (postversion hook).

use crate::env::{Env, Io, Res};
use crate::error::JsError;
use crate::{fs_scan, jsrepl, package_json, proc};
use gt_core::rx::{self, Rx};
use gt_core::s16::{self, u};
use std::io::Write;
use std::path::PathBuf;

/// The notes of one version: its section up to the next, or a one-line fallback.
pub fn release_notes(changelog: &[u16], version: &str, tag: &str) -> Result<String, JsError> {
    let escaped = s16::string(&rx::escape(&u(version)));
    // The original builds this pattern in a template literal, so `\n` is a real newline character.
    let pattern = format!("## \\[{escaped}\\][^\n]*\n([\\s\\S]*?)(?=\n## \\[|$)");
    let re = Rx::try_new(&pattern, "")
        .map_err(|e| JsError::syntax_error(e.trim_start_matches("SyntaxError: ")))?;
    let Some(m) = re.find(changelog, 0) else {
        return Ok(format!("Release {tag}"));
    };
    let trimmed = s16::trim(m.get(changelog, 1).unwrap_or(&[])).to_vec();
    let dashes = rx::fixed(r"\n---\s*$", "");
    let stripped = jsrepl::replace_rx(&trimmed, &dashes, false, &[]);
    Ok(s16::string(s16::trim(&stripped)))
}

/// A notes file nobody else can have made: created exclusively in the temp directory.
fn notes_file(env: &Env, notes: &str) -> Result<PathBuf, JsError> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    for attempt in 0..100u32 {
        let suffix = if attempt == 0 {
            String::new()
        } else {
            format!("-{attempt}")
        };
        let path = env.tmpdir.join(format!("gt-release-{stamp}{suffix}.txt"));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut f) => {
                f.write_all(notes.as_bytes())
                    .map_err(|e| JsError::fs_path(&e, "write", &path))?;
                return Ok(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(JsError::fs_path(&e, "open", &path)),
        }
    }
    Err(JsError::error(
        "EEXIST: file already exists, open a release notes file",
    ))
}

pub fn run(env: &Env, _io: &mut Io) -> Res<()> {
    let version = package_json::destructured_version(&env.root)?;
    let shown = s16::string(&gt_core::jsval::template(version.as_ref()));
    let tag = format!("v{shown}");
    let changelog = u(&fs_scan::read(&env.root, "CHANGELOG.md")?);
    let notes = release_notes(
        &changelog,
        &package_json::require_string(version.as_ref())?,
        &tag,
    )?;
    let file = notes_file(env, &notes)?;
    let file_arg = file.to_string_lossy().into_owned();
    let args = [
        "release",
        "create",
        &tag,
        "--title",
        &tag,
        "--notes-file",
        &file_arg,
    ];
    let result = proc::inherit("gh", &args, &env.root, env.path.as_ref());
    // best effort, as the original
    let _ = std::fs::remove_file(&file);
    Ok(result?)
}

#[cfg(test)]
#[path = "create_release_tests.rs"]
mod tests;
