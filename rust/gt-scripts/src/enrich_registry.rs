//! scripts/enrich-registry.mjs: add bestPracticesPaths and urlPatterns to every registry entry
//! that lacks them, with smart defaults from the docsUrl domain.

use crate::env::{Env, Io, Res};
use crate::{doc_maps, fs_scan, jsjson, jsrepl};
use gt_core::rx;
use gt_core::s16::{self, U, u};
use gt_core::utf16;
use serde_json::Value;

const REGISTRY_PATH: &str = "docs/private/registry.ts";
const SKIPPED_PREFIXES: [&str; 5] = ["mdn/", "owasp/", "auth/", "security/", "web/"];

fn includes(text: &[u16], needle: &str) -> bool {
    utf16::index_of(text, &u(needle), 0).is_some()
}

/// new URL(docsUrl).hostname, None where the URL does not parse.
fn hostname(docs_url: &str) -> Option<String> {
    let url = url::Url::parse(docs_url).ok()?;
    Some(url.host_str().unwrap_or("").to_owned())
}

fn list(paths: &[String]) -> String {
    jsjson::stringify(
        &Value::Array(paths.iter().cloned().map(Value::String).collect()),
        None,
    )
}

pub fn run(env: &Env, io: &mut Io) -> Res<()> {
    let content = u(&fs_scan::read_rel(&env.root, REGISTRY_PATH)?);
    let entry = rx::fixed(
        r#"(\s*\{\s*\n\s*id:\s*"([^"]+)"[\s\S]*?docsUrl:\s*"([^"]+)"[\s\S]*?)(\s*\},)"#,
        "g",
    );
    let (mut bp_added, mut url_added) = (0, 0);
    let mut replacements: Vec<(U, U)> = Vec::new();
    for m in entry.all(&content) {
        let group = |i: usize| m.get(&content, i).unwrap_or(&[]);
        let (full, body, closing) = (&content[m.start()..m.end()], group(1), group(4));
        let id = s16::string(group(2));
        if SKIPPED_PREFIXES.iter().any(|p| id.starts_with(p)) {
            continue;
        }
        let mut additions = String::new();
        if !includes(full, "bestPracticesPaths") {
            let Some(host) = hostname(&s16::string(group(3))) else {
                continue;
            };
            if let Some(paths) = doc_maps::bp_paths(&host) {
                additions += &format!("    bestPracticesPaths: {},\n", list(&paths));
                bp_added += 1;
            }
        }
        if !includes(full, "urlPatterns") {
            let Some(host) = hostname(&s16::string(group(3))) else {
                continue;
            };
            if let Some(patterns) = doc_maps::url_patterns(&host) {
                additions += &format!("    urlPatterns: {},\n", list(&patterns));
                url_added += 1;
            }
        }
        if !additions.is_empty() {
            replacements.push((full.to_vec(), [body, &u(&additions), closing].concat()));
        }
    }
    // Apply replacements in reverse order to preserve positions
    let modified = replacements.iter().rev().fold(content, |text, (old, new)| {
        jsrepl::replace_str(&text, old, new)
    });
    fs_scan::write_rel(&env.root, REGISTRY_PATH, &s16::string(&modified))?;
    io.log(&format!("Added bestPracticesPaths to {bp_added} entries"));
    io.log(&format!("Added urlPatterns to {url_added} entries"));
    Ok(())
}

#[cfg(test)]
#[path = "enrich_registry_tests.rs"]
mod tests;
