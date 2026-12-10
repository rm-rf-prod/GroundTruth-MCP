//! What the server exposes besides the registry: audit rules, prompts, resources, manifests, topic map (data-surface.mjs).
//! Everything is parsed from src/ at render time; a parse that finds nothing fails instead of drawing zeros.

use crate::collate::locale_compare;
use crate::fsscan::{count_matches, read};
use crate::jsv::R;
use crate::theme::SEVERITIES;
use gt_core::{rx, s16};
use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::path::Path;

const FALLBACK_LABEL: [(&str, &str); 5] = [
    ("npm", "npm"),
    ("pypi", "PyPI"),
    ("crates", "crates.io"),
    ("go", "Go modules"),
    ("github", "GitHub"),
];

/// Group 1 of every match of a global pattern.
fn groups(t: &[u16], pattern: &str, flags: &str) -> Vec<String> {
    let re = rx::fixed(pattern, flags);
    re.all(t)
        .iter()
        .filter_map(|m| m.get(t, 1))
        .map(s16::string)
        .collect()
}

fn names(t: &[u16], (pattern, flags): (&str, &str), what: &str) -> R<Vec<String>> {
    let found = groups(t, pattern, flags);
    if found.is_empty() {
        return Err(format!("{what}: nothing found in source"));
    }
    Ok(found)
}

fn by_severity(counts: &[usize; 4]) -> Value {
    let mut o = Map::new();
    for (s, n) in SEVERITIES.iter().zip(counts) {
        o.insert((*s).to_owned(), json!(n));
    }
    Value::Object(o)
}

/// Audit rules by category and severity, plus the file extensions gt_audit reads.
pub fn load_audit(root: &Path) -> R<Value> {
    let src = read(root, "src/sources/audit-patterns.ts")?;
    let t = s16::u(&src);
    let row = rx::fixed(
        "^\\s+category:\\s+\"([^\"]+)\",\\s*\\n\\s+severity:\\s+\"(critical|high|medium|low)\"",
        "gm",
    );
    let rows: Vec<(String, usize)> = row
        .all(&t)
        .iter()
        .filter_map(|m| {
            let sev = s16::string(m.get(&t, 2)?);
            Some((
                s16::string(m.get(&t, 1)?),
                SEVERITIES.iter().position(|s| *s == sev)?,
            ))
        })
        .collect();
    let total = count_matches(&src, &rx::fixed("^\\s+category:\\s+\"", "gm"));
    if total == 0 || rows.len() != total {
        return Err(format!(
            "audit parse mismatch: {total} rules, {} with a severity",
            rows.len()
        ));
    }
    let mut cats: Vec<(String, usize, [usize; 4])> = Vec::new();
    for (name, sev) in &rows {
        let i = cats.iter().position(|c| &c.0 == name).unwrap_or_else(|| {
            cats.push((name.clone(), 0, [0; 4]));
            cats.len() - 1
        });
        cats[i].1 += 1;
        cats[i].2[*sev] += 1;
    }
    cats.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| locale_compare(&a.0, &b.0)));
    let mut totals = [0usize; 4];
    for (_, sev) in &rows {
        totals[*sev] += 1;
    }
    let scan = s16::u(&read(root, "src/tools/audit-scan.ts")?);
    let found = rx::fixed("SOURCE_EXT\\s*=\\s*new Set\\(\\[([^\\]]+)\\]", "").find(&scan, 0);
    let Some(list) = found.as_ref().and_then(|m| m.get(&scan, 1)) else {
        return Err("audit-scan.ts: SOURCE_EXT not found".to_owned());
    };
    let categories: Vec<Value> = cats
        .iter()
        .map(|(name, n, sev)| json!({ "name": name, "total": n, "severity": by_severity(sev) }))
        .collect();
    Ok(json!({
        "total": total,
        "categories": categories,
        "severity": by_severity(&totals),
        "extensions": groups(list, "\"(\\.\\w+)\"", "g"),
    }))
}

pub fn load_surface(root: &Path) -> R<Value> {
    let types = s16::u(&read(root, "src/types.ts")?);
    let found =
        rx::fixed("interface LibraryMatch[\\s\\S]*?source:\\s*([^;]+);", "").find(&types, 0);
    let Some(source) = found.as_ref().and_then(|m| m.get(&types, 1)) else {
        return Err("types.ts: LibraryMatch.source not found".to_owned());
    };
    let fallbacks: Vec<String> = groups(source, "\"(\\w+)\"", "g")
        .into_iter()
        .filter(|s| s != "registry")
        .map(|s| {
            FALLBACK_LABEL
                .iter()
                .find(|(k, _)| *k == s)
                .map_or(s, |(_, v)| (*v).to_owned())
        })
        .collect();

    let topic_src = s16::u(&read(root, "src/sources/topic-urls.ts")?);
    let start = s16::index_of(&topic_src, "export const TOPIC_URL_MAP", 0);
    let body = &topic_src[start.unwrap_or(topic_src.len())..];
    let topics = names(body, ("^\\s{4}name:\\s+\"([^\"]+)\"", "gm"), "topic map")?.len();
    let hosts: HashSet<String> = groups(body, "\"https?:\\/\\/(?:www\\.)?([^/\"]+)", "g")
        .into_iter()
        .collect();

    let prompts = names(
        &s16::u(&read(root, "src/server/prompts.ts")?),
        ("registerPrompt\\(\\s*\"([^\"]+)\"", "g"),
        "prompts",
    )?;
    let resources = names(
        &s16::u(&read(root, "src/server/resources.ts")?),
        ("registerResource\\(\\s*\"([^\"]+)\"", "g"),
        "resources",
    )?;
    let manifests = names(
        &s16::u(&read(root, "src/utils/deps/manifest.ts")?),
        ("\\{\\s*file:\\s*\"([^\"]+)\"", "g"),
        "manifests",
    )?;
    Ok(json!({
        "prompts": prompts, "resources": resources, "manifests": manifests,
        "fallbacks": fallbacks, "topics": topics, "topicHosts": hosts.len(),
    }))
}
