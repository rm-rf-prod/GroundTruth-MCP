//! Whole runs of the render entry point in a scratch folder, against fake browsers.

use super::fake::chrome;
use super::{Temp, json, temp, write_tree};
use gt_images::rasterize::{Kind, Renderer};
use gt_images::render::{Options, render};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

pub fn tree_files(language: &str) -> Map<String, Value> {
    let mut files = ok_files();
    let registry = format!(
        "export const R = [\n  {{\n    id: \"a\",\n    language: [\"{language}\"],\n  }},\n];\n"
    );
    files.insert("src/sources/registry.ts".into(), Value::String(registry));
    files
}

pub struct Run {
    pub dir: Temp,
    pub out: PathBuf,
    pub result: Result<(), String>,
    pub log: String,
}

pub fn go(
    tag: &str,
    files: &Map<String, Value>,
    bench: Option<PathBuf>,
    find: impl FnOnce(&Path) -> Result<Renderer, String>,
) -> Run {
    let dir = temp(tag);
    write_tree(&dir.join("root"), files);
    let out = dir.join("out/nested");
    let mut log = Vec::new();
    let o = Options {
        root: dir.join("root"),
        out: out.clone(),
        out_label: "assets".into(),
        bench,
    };
    let result = render(&o, || find(&dir), &mut log);
    Run {
        dir,
        out,
        result,
        log: String::from_utf8_lossy(&log).into_owned(),
    }
}

/// The tree of the "ok" case plus the committed bench file the renderer reads by default.
pub fn ok_files() -> Map<String, Value> {
    let trees = json("trees.json");
    let ok = trees
        .as_array()
        .and_then(|t| t.iter().find(|x| x["name"] == "ok"))
        .cloned()
        .unwrap_or_default();
    let mut files = ok["files"].as_object().cloned().unwrap_or_default();
    let bench = std::fs::read_to_string(super::repo_root().join("scripts/images/bench.json"))
        .unwrap_or_default();
    files.insert("scripts/images/bench.json".into(), Value::String(bench));
    files
}

pub fn fake(dir: &Path) -> Result<Renderer, String> {
    Ok(Renderer {
        kind: Kind::Chrome,
        bin: chrome(dir, "fake").to_string_lossy().into_owned(),
    })
}
