//! scripts/lib/surface-stats.mjs: the library, tool, pattern and test counts that llms.txt,
//! server.json and package.json state about the project.

use crate::error::JsError;
use crate::stat_source::{StatSource, read_error};
use crate::{fs_scan, jsjson, json_parse, jsrepl};
use gt_core::rx::Rx;
use gt_core::s16::{self, U, u};
use serde_json::Value;
use std::path::Path;

/// The MCP registry rejects a longer server.json description.
pub const SERVER_JSON_DESCRIPTION_MAX: usize = 100;

fn library_claim() -> Rx {
    gt_core::rx::fixed(r"\b\d+\+(\s+curated)?\s+libraries\b", "g")
}

/// `${stats.libraryBadgeSize}+$1 libraries`.
fn claim_replacement(stats: &dyn StatSource) -> Result<U, JsError> {
    Ok([stats.text("libraryBadgeSize")?, u("+$1 libraries")].concat())
}

fn tpl(parts: &[&[u16]]) -> U {
    parts.concat()
}

/// llms.txt count claims. Release-note prose ("expands the registry to N libraries") is history and stays.
pub fn apply_llms_stats(text: &[u16], stats: &dyn StatSource) -> Result<U, JsError> {
    let claim = claim_replacement(stats)?;
    let mut out = jsrepl::replace_rx(text, &library_claim(), true, &claim);
    let tools = tpl(&[&u("## Tools ("), &stats.text("toolCount")?, &u(")")]);
    out = jsrepl::rep(&out, r"^## Tools \(\d+\)$", "m", &tools);
    let (patterns, categories) = (stats.text("patternCount")?, stats.text("categoryCount")?);
    let audit = tpl(&[
        &patterns,
        &u(" code audit patterns across "),
        &categories,
        &u(" categories"),
    ]);
    out = jsrepl::rep(
        &out,
        r"\b\d+ code audit patterns across \d+ categories\b",
        "",
        &audit,
    );
    let (tests, files) = (stats.text("testCount")?, stats.text("testFileCount")?);
    let across = tpl(&[&tests, &u(" tests across "), &files, &u(" files")]);
    Ok(jsrepl::rep(
        &out,
        r"\b\d+ tests across \d+ files\b",
        "",
        &across,
    ))
}

fn nullish(v: Option<&Value>) -> Option<&'static str> {
    match v {
        None => Some("undefined"),
        Some(Value::Null) => Some("null"),
        Some(x) if gt_core::js::is_undefined(x) => Some("undefined"),
        Some(_) => None,
    }
}

/// server.json: the description's count claim, then the file re-serialized with two-space indent.
pub fn apply_server_json_stats(text: &[u16], stats: &dyn StatSource) -> Result<String, JsError> {
    let mut json = json_parse::parse(text)?;
    if matches!(json, Value::Null) {
        return Err(read_error("null", "description"));
    }
    let desc = jsjson::plain_object(&json).and_then(|m| m.get("description"));
    if let Some(of) = nullish(desc) {
        return Err(read_error(of, "replace"));
    }
    let claim = claim_replacement(stats)?;
    let Some(Value::String(desc)) = desc else {
        return Err(JsError::type_error(
            "json.description.replace is not a function",
        ));
    };
    let new = jsrepl::replace_rx(&u(desc), &library_claim(), true, &claim);
    if new.len() > SERVER_JSON_DESCRIPTION_MAX {
        let shown = s16::string(&new);
        return Err(JsError::error(format!(
            "server.json description is {} chars, max {SERVER_JSON_DESCRIPTION_MAX}: {shown}",
            new.len()
        )));
    }
    if let Some(m) = jsjson::plain_object_mut(&mut json) {
        m.insert("description".into(), Value::String(s16::string(&new)));
    }
    Ok(jsjson::stringify(&json, Some(2)) + "\n")
}

/// Edits only the description line, so the rest of package.json keeps its formatting.
pub fn apply_package_json_stats(text: &[u16], stats: &dyn StatSource) -> Result<U, JsError> {
    let re = gt_core::rx::fixed(r#"^(\s*"description":\s*")(.*)(",?)$"#, "m");
    let Some(m) = re.find(text, 0) else {
        return Ok(text.to_vec());
    };
    let (open, desc, close) = (
        m.get(text, 1).unwrap_or(&[]),
        m.get(text, 2).unwrap_or(&[]),
        m.get(text, 3).unwrap_or(&[]),
    );
    let new = jsrepl::replace_rx(desc, &library_claim(), true, &claim_replacement(stats)?);
    Ok([&text[..m.start()], open, &new, close, &text[m.end()..]].concat())
}

fn rewrite(
    root: &Path,
    rel: &str,
    apply: impl Fn(&[u16]) -> Result<U, JsError>,
) -> Result<(), JsError> {
    let before = fs_scan::read(root, rel)?;
    let after = s16::string(&apply(&u(&before))?);
    if after != before {
        fs_scan::write(root, rel, &after)?;
    }
    Ok(())
}

/// Count claims outside README: llms.txt, server.json and the package.json description.
pub fn update_public_surfaces(root: &Path, stats: &dyn StatSource) -> Result<(), JsError> {
    rewrite(root, "llms.txt", |t| apply_llms_stats(t, stats))?;
    rewrite(root, "server.json", |t| {
        apply_server_json_stats(t, stats).map(|s| u(&s))
    })?;
    rewrite(root, "package.json", |t| apply_package_json_stats(t, stats))
}

#[cfg(test)]
#[path = "surface_stats_tests.rs"]
mod tests;
