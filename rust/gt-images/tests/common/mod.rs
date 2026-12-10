//! Shared by the integration tests: fixture files and the calls the generated cases name.

#![expect(dead_code, reason = "each test binary uses a part of this module")]

pub mod fake;
pub mod run;

use gt_images::jsv::{num, st, undef};
use gt_images::{architecture, cli, coverage, ecos, hero, performance, shapes, theme};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

pub const PINNED_MS: f64 = 1_700_000_000_000.0;

pub fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn repo_root() -> PathBuf {
    crate_dir().join("../..")
}

pub fn fixture(name: &str) -> String {
    let path = crate_dir().join("tests/fixtures").join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

pub fn json(name: &str) -> Value {
    serde_json::from_str(&fixture(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// A value printed the way a JS caller would see it: key order kept, so two values compare as text.
pub fn text(v: &Value) -> String {
    serde_json::to_string(v).unwrap_or_default()
}

/// Replaces every {"$ref": name} with the named value.
pub fn with_refs(v: &Value, refs: &Map<String, Value>) -> Value {
    match v {
        Value::Array(a) => Value::Array(a.iter().map(|x| with_refs(x, refs)).collect()),
        Value::Object(o) => match (o.len(), o.get("$ref").and_then(Value::as_str)) {
            (1, Some(name)) => refs.get(name).cloned().unwrap_or_else(undef),
            _ => Value::Object(
                o.iter()
                    .map(|(k, x)| (k.clone(), with_refs(x, refs)))
                    .collect(),
            ),
        },
        other => other.clone(),
    }
}

/// The text an error carries across the bridge: the class name in front, none for a plain Error.
pub fn error_text(class: &str, message: &str) -> String {
    if class == "Error" {
        message.to_owned()
    } else {
        format!("{class}: {message}")
    }
}

/// The drawing function a case names, called with its arguments.
pub fn call(name: &str, args: &[Value]) -> Result<Value, String> {
    let g = |i: usize| args.get(i).cloned().unwrap_or_else(undef);
    match name {
        "esc" => Ok(st(theme::esc(&g(0)))),
        "text" => shapes::text(&g(0), &g(1), &g(2), &g(3)).map(st),
        "rect" => shapes::rect(&g(0), &g(1), &g(2), &g(3), &g(4)).map(st),
        "line" => Ok(st(shapes::line(
            &g(0),
            &g(1),
            &g(2),
            &g(3),
            &g(4),
            &g(5),
            &g(6),
        ))),
        "hbar" => Ok(st(theme::hbar(&g(0), &g(1), &g(2), &g(3), &g(4), &g(5)))),
        "textWidth" => theme::text_width(&g(0), &g(1), &g(2)).map(num),
        "svgDoc" => theme::svg_doc(&g(0)).map(st),
        "glowFilter" => Ok(st(theme::glow_filter(&g(0), &g(1), &g(2)))),
        "verdict" => performance::verdict_value(&g(0)),
        "performanceSvg" => performance::performance_svg(&g(0)).map(st),
        "topEcosystems" => ecos::top_ecosystems(&g(0), &g(1)),
        "heroSvg" => hero::hero_svg(&g(0)).map(st),
        "architectureSvg" => architecture::architecture_svg(&g(0)).map(st),
        "coverageSvg" => coverage::coverage_svg(&g(0)).map(st),
        "cliSvg" => cli::cli_svg(&g(0), &cli::iso_date(PINNED_MS)).map(st),
        other => panic!("no function named {other}"),
    }
}

pub fn write_tree(dir: &Path, files: &Map<String, Value>) {
    for (rel, content) in files {
        let path = dir.join(rel);
        std::fs::create_dir_all(path.parent().unwrap_or(dir)).unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(&path, content.as_str().unwrap_or_default())
            .unwrap_or_else(|e| panic!("{e}"));
    }
}

/// A fresh empty folder below the system temp dir, removed when dropped.
pub struct Temp(PathBuf);

impl std::ops::Deref for Temp {
    type Target = PathBuf;
    fn deref(&self) -> &PathBuf {
        &self.0
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn temp(tag: &str) -> Temp {
    let dir = std::env::temp_dir().join(format!("gt-images-test-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    Temp(dir)
}
