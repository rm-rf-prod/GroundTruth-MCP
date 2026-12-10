//! Every number drawn in an image is read here, from source, at render time (data.mjs loadStats).

use crate::collate::locale_compare;
use crate::data_surface::{load_audit, load_surface};
use crate::fsscan::{count_matches, io_text, read, read_path};
use crate::jsv::{self, R, V};
use gt_core::{json_js, rx, s16};
use serde_json::json;
use std::path::Path;

/// Raw language values to one ecosystem label. TS and JS share npm, so they are one ecosystem.
const ECOSYSTEM: [(&str, &str); 24] = [
    ("typescript", "JavaScript / TypeScript"),
    ("javascript", "JavaScript / TypeScript"),
    ("python", "Python"),
    ("go", "Go"),
    ("rust", "Rust"),
    ("java", "Java"),
    ("kotlin", "Kotlin"),
    ("scala", "Scala"),
    ("agnostic", "Language-agnostic"),
    ("c", "C / C++"),
    ("cpp", "C / C++"),
    ("c++", "C / C++"),
    ("csharp", "C#"),
    ("css", "CSS"),
    ("html", "HTML"),
    ("php", "PHP"),
    ("ruby", "Ruby"),
    ("elixir", "Elixir"),
    ("swift", "Swift"),
    ("dart", "Dart"),
    ("sql", "SQL"),
    ("yaml", "YAML"),
    ("json", "JSON"),
    ("bash", "Shell"),
];

/// charAt(0).toUpperCase() + slice(1); a surrogate pair at the start is two halves that rejoin unchanged.
fn capitalize(lang: &str) -> String {
    let units: Vec<u16> = lang.encode_utf16().collect();
    match units.first().and_then(|u| char::from_u32(u32::from(*u))) {
        Some(c) => c.to_uppercase().collect::<String>() + &String::from_utf16_lossy(&units[1..]),
        None => lang.to_owned(),
    }
}

fn ecosystem_of(lang: &str) -> String {
    ECOSYSTEM
        .iter()
        .find(|(k, _)| *k == lang)
        .map_or_else(|| capitalize(lang), |(_, v)| (*v).to_owned())
}

/// Tool names as declared by registerTool("gt_...") in src/tools, alphabetical.
fn tool_names(root: &Path) -> R<Vec<String>> {
    let dir = root.join("src/tools");
    let entries = std::fs::read_dir(&dir).map_err(|e| io_text(&e, "scandir", &dir))?;
    let re = rx::fixed("registerTool\\(\\s*\"(gt_\\w+)\"", "g");
    let mut names = std::collections::BTreeSet::new();
    for entry in entries {
        let name = entry
            .map_err(|e| io_text(&e, "scandir", &dir))?
            .file_name()
            .to_string_lossy()
            .into_owned();
        if !name.ends_with(".ts") || name.ends_with(".test.ts") {
            continue;
        }
        let text = s16::u(&read_path(&dir.join(&name))?);
        names.extend(
            re.all(&text)
                .iter()
                .filter_map(|m| m.get(&text, 1))
                .map(s16::string),
        );
    }
    Ok(names.into_iter().collect())
}

/// The libraries' language lists, lower-cased, one per "language: [...]" entry.
fn language_lists(registry: &str) -> Vec<Vec<String>> {
    let text = s16::u(registry);
    let arrays = rx::fixed("^\\s+language:\\s*\\[([^\\]]*)\\]", "gm");
    let quoted = rx::fixed("\"([^\"]+)\"", "g");
    arrays
        .all(&text)
        .iter()
        .filter_map(|m| m.get(&text, 1))
        .map(|inner| {
            let found = quoted.all(inner);
            found
                .iter()
                .filter_map(|x| x.get(inner, 1))
                .map(|l| s16::string(l).to_lowercase())
                .collect()
        })
        .collect()
}

pub fn load_stats(root: &Path) -> R<V> {
    let registry = read(root, "src/sources/registry.ts")?;
    let libraries = count_matches(&registry, &rx::fixed("^\\s+id:\\s+\"", "gm"));
    let lists = language_lists(&registry);
    if libraries == 0 || lists.len() != libraries {
        return Err(format!(
            "registry parse mismatch: {libraries} ids vs {} language arrays",
            lists.len()
        ));
    }
    let mut per_library: Vec<Vec<String>> = Vec::new();
    let mut counts: Vec<(String, usize)> = Vec::new();
    for langs in &lists {
        let mut set: Vec<String> = Vec::new();
        for l in langs {
            let eco = ecosystem_of(l);
            if !set.contains(&eco) {
                set.push(eco);
            }
        }
        for eco in &set {
            match counts.iter_mut().find(|c| &c.0 == eco) {
                Some(c) => c.1 += 1,
                None => counts.push((eco.clone(), 1)),
            }
        }
        per_library.push(set);
    }
    counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| locale_compare(&a.0, &b.0)));
    let audit = load_audit(root)?;
    let surface = load_surface(root)?;
    let facts = json!({
        "llmsTxt": count_matches(&registry, &rx::fixed("^\\s+llmsTxtUrl:\\s+\"", "gm")),
        "bestPractices": count_matches(&registry, &rx::fixed("^\\s+bestPracticesPaths:\\s*\\[\\s*\"", "gm")),
    });
    let tools_src = read(root, "src/server/register-tools.ts")?;
    let tool_count = count_matches(&tools_src, &rx::fixed("register\\w+Tool\\s*\\(", "g"));
    let names = tool_names(root)?;
    if names.len() != tool_count {
        return Err(format!(
            "tool mismatch: register-tools.ts registers {tool_count}, src/tools declares {}",
            names.len()
        ));
    }
    let pkg = read(root, "package.json")?;
    let parsed = json_js::parse(&pkg).ok_or("SyntaxError: package.json is not valid JSON")?;
    let version = jsv::get(&parsed, "version")?;
    let total = jsv::get(&audit, "total")?;
    let categories = jsv::get(&jsv::get(&audit, "categories")?, "length")?;
    Ok(json!({
        "libraries": libraries,
        "ecosystems": counts.iter().map(|(label, count)| json!({ "label": label, "count": count })).collect::<Vec<_>>(),
        "perLibrary": per_library.iter().map(|s| json!({ "$set": s })).collect::<Vec<_>>(),
        "registryFacts": facts,
        "audit": audit,
        "surface": surface,
        "toolCount": tool_count,
        "toolNames": names,
        "version": version,
        "auditPatterns": total,
        "auditCategories": categories,
    }))
}
