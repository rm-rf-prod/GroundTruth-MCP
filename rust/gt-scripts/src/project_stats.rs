//! scripts/lib/project-stats.mjs: live counts derived from source. Paths follow the module
//! layout: the audit rule table lives in src/sources, tool registration in src/server.

use crate::env::{Env, Fail, Io, Res};
use crate::error::JsError;
use crate::stat_source::Stats;
use crate::{fs_scan, jsjson, json_parse, jspath, proc};
use gt_core::rx;
use gt_core::s16::{U, u};
use serde_json::Value;
use std::collections::HashSet;
use std::path::Path;
use std::process::Stdio;

fn count(text: &str, source: &str, flags: &str) -> usize {
    fs_scan::count_matches(&u(text), &rx::fixed(source, flags))
}

/// Registry entries in the shipped table, one `id:` line each. Never read back from constants.ts.
pub fn compute_library_count(root: &Path) -> Result<usize, JsError> {
    Ok(count(
        &fs_scan::read(root, "src/sources/registry.ts")?,
        r#"^\s+id:\s+""#,
        "gm",
    ))
}

/// Live counts derived from source.
pub fn compute_stats(env: &Env, io: &mut Io) -> Res<Stats> {
    let root = env.root.as_path();
    let patterns = fs_scan::read(root, "src/sources/audit-patterns.ts")?;
    let pattern_count = count(&patterns, r#"^\s+category:\s+""#, "gm");
    let text: U = u(&patterns);
    // The first quoted group of each `category: "x"` match is the capture of the outer pattern.
    let categories: HashSet<U> = rx::fixed(r#"category:\s+"([^"]+)""#, "g")
        .all(&text)
        .iter()
        .filter_map(|m| m.get(&text, 1).map(<[u16]>::to_vec))
        .collect();
    let tools = fs_scan::read(root, "src/server/register-tools.ts")?;
    let tool_count = count(&tools, r"register\w+Tool\s*\(", "g");
    let mut tests = Vec::new();
    fs_scan::find_test_files(root, "src", &mut tests)?;
    let library_badge_size = compute_library_count(root)?;
    let test_count = run_test_count(env, io)?;
    Ok(Stats {
        library_badge_size,
        pattern_count,
        category_count: categories.len(),
        tool_count,
        test_file_count: tests.len(),
        test_count,
    })
}

/// Never write a wrong test-count badge: a missing vitest report fails instead of counting by grep.
fn run_test_count(env: &Env, io: &mut Io) -> Res<Value> {
    match vitest_total(env) {
        Ok(n) => Ok(n),
        Err(e) => {
            io.error(&format!(
                "update-stats: vitest stats unavailable \u{2014} {}",
                e.message
            ));
            Err(Fail::Exit(1))
        }
    }
}

fn vitest_total(env: &Env) -> Result<Value, JsError> {
    let stats_file = jspath::join(&[&env.root.to_string_lossy(), ".vitest-stats.json"]);
    let out_arg = format!("--outputFile={stats_file}");
    let args = ["vitest", "run", "--reporter=json", &out_arg];
    let ran = proc::capture("npx", &args, &env.root, env.path.as_ref(), Stdio::null());
    if !ran.is_some_and(|r| r.success) {
        let shown =
            format!("npx vitest run --reporter=json --outputFile=\"{stats_file}\" 2>/dev/null");
        return Err(JsError::error(format!("Command failed: {shown}")));
    }
    let path = Path::new(&stats_file);
    if !path.exists() {
        return Ok(Value::from(0));
    }
    let report = json_parse::parse(&u(&fs_scan::read_path(path)?))?;
    // best effort, as the original
    let _ = std::fs::remove_file(path);
    if report.is_null() {
        return Err(crate::stat_source::read_error("null", "numTotalTests"));
    }
    let total = jsjson::plain_object(&report)
        .and_then(|m| m.get("numTotalTests"))
        .filter(|v| !v.is_null())
        .cloned();
    Ok(total.unwrap_or_else(|| Value::from(0)))
}

#[cfg(test)]
#[path = "project_stats_tests.rs"]
mod tests;
