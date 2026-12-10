//! `extractSnippets`: fenced code blocks with their nearest heading and preceding prose.

use super::text::{FENCE, HEADING, head16, len16, strip_formatting, trim, units};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::collections::HashSet;

const MIN_CODE_LENGTH: usize = 20;
const MAX_CODE_LENGTH: usize = 4000;
const MAX_DESCRIPTION_LENGTH: usize = 280;
const MAX_TITLE_LENGTH: usize = 120;

pub fn normalize_language(raw: &str) -> String {
    let lower = raw.to_lowercase();
    let lower = trim(&lower);
    let alias = match lower {
        "js" | "jsx" => "javascript",
        "ts" | "tsx" => "typescript",
        "py" => "python",
        "rb" => "ruby",
        "rs" => "rust",
        "kt" => "kotlin",
        "cs" | "c#" => "csharp",
        "sh" | "shell" | "zsh" => "bash",
        "yml" => "yaml",
        "md" => "markdown",
        "txt" | "" => "text",
        "c++" => "cpp",
        "f#" => "fsharp",
        "htm" => "html",
        "json5" => "json",
        "gql" => "graphql",
        "psql" => "sql",
        "docker" => "dockerfile",
        "proto" => "protobuf",
        "terraform" | "tf" => "hcl",
        other => other,
    };
    alias.to_owned()
}

fn snippet_id(library: &str, version: Option<&str>, title: &[u16], code: &str) -> String {
    let mut key = units(&format!("{library}|{}|", version.unwrap_or("latest")));
    key.extend_from_slice(title);
    key.push(u16::from(b'|'));
    key.extend(head16(&units(code), 80));
    // Node hashes a string as UTF-8 with lone surrogates as U+FFFD, as from_utf16_lossy does.
    let hash = Sha256::digest(String::from_utf16_lossy(&key).as_bytes());
    hash.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

fn describe_from_prose(prose: &[String]) -> Vec<u16> {
    let joined = prose.join("\n");
    if trim(&joined).is_empty() {
        return Vec::new();
    }
    let clean = units(&strip_formatting(trim(&joined)));
    if clean.len() <= MAX_DESCRIPTION_LENGTH {
        return clean;
    }
    let mut cut = head16(&clean, MAX_DESCRIPTION_LENGTH);
    let last_stop = [". ", "! ", "? "]
        .iter()
        .filter_map(|p| cut.windows(2).rposition(|w| w == units(p).as_slice()))
        .max();
    match last_stop {
        Some(i) if i > MAX_DESCRIPTION_LENGTH / 2 => cut[..=i].to_vec(),
        _ => {
            cut.push(0x2026);
            cut
        }
    }
}

fn fallback_title(language: &str, code: &str, library: &str) -> Vec<u16> {
    let first = code
        .split('\n')
        .map(trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    if !first.is_empty() && len16(first) <= MAX_TITLE_LENGTH {
        let mut t = units(&format!("{library}: "));
        t.extend(head16(&units(&strip_formatting(first)), MAX_TITLE_LENGTH));
        return t;
    }
    units(&format!("{library} {language} example"))
}

struct Open {
    fence: String,
    language: String,
}

pub fn extract(content: &str, library: &str, source: &str, version: Option<&str>) -> Vec<Value> {
    if len16(content) < 50 {
        return Vec::new();
    }
    let mut snippets = Vec::new();
    let mut seen: HashSet<Vec<u16>> = HashSet::new();
    let mut headings: Vec<(usize, String)> = Vec::new();
    let mut prose: Vec<String> = Vec::new();
    let mut code_lines: Vec<&str> = Vec::new();
    let mut open: Option<Open> = None;

    for raw in content.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if let Some(o) = &open {
            let t = trim(line);
            let ch = o.fence.chars().next().unwrap_or('`');
            let rest = t.trim_start_matches(ch);
            if len16(t) - len16(rest) >= o.fence.len() && trim(rest).is_empty() {
                let code = trim(&code_lines.join("\n")).to_owned();
                let n = len16(&code);
                if (MIN_CODE_LENGTH..=MAX_CODE_LENGTH).contains(&n) {
                    let heading = headings.last().map_or("", |h| h.1.as_str());
                    let title = if heading.is_empty() {
                        fallback_title(&o.language, &code, library)
                    } else {
                        head16(&units(&strip_formatting(heading)), MAX_TITLE_LENGTH)
                    };
                    let mut key = title.clone();
                    key.push(u16::from(b'|'));
                    key.extend(head16(&units(&code), 200));
                    if seen.insert(key) {
                        let mut s = Map::new();
                        s.insert(
                            "id".into(),
                            snippet_id(library, version, &title, &code).into(),
                        );
                        s.insert("library".into(), library.into());
                        s.insert("title".into(), crate::js::utf16_string(&title));
                        s.insert(
                            "description".into(),
                            crate::js::utf16_string(&describe_from_prose(&prose)),
                        );
                        s.insert("code".into(), code.into());
                        s.insert("language".into(), normalize_language(&o.language).into());
                        s.insert("source".into(), source.into());
                        s.insert("score".into(), 0.into());
                        if let Some(v) = version {
                            s.insert("version".into(), v.into());
                        }
                        snippets.push(Value::Object(s));
                    }
                }
                code_lines.clear();
                open = None;
                prose.clear();
                continue;
            }
            code_lines.push(line);
            continue;
        }
        let lu = units(line);
        if let Some(m) = FENCE.find(&lu, 0) {
            let g = |i| {
                m.get(&lu, i)
                    .map_or_else(String::new, String::from_utf16_lossy)
            };
            open = Some(Open {
                fence: g(1),
                language: g(2),
            });
            continue;
        }
        if let Some(m) = HEADING.find(&lu, 0) {
            let level = m.get(&lu, 1).map_or(1, <[u16]>::len);
            let text = m
                .get(&lu, 2)
                .map_or_else(String::new, String::from_utf16_lossy);
            while headings.last().is_some_and(|h| h.0 >= level) {
                headings.pop();
            }
            headings.push((level, text));
            prose.clear();
            continue;
        }
        if !trim(line).is_empty() {
            prose.push(line.to_owned());
            if prose.len() > 8 {
                prose.drain(..prose.len() - 8);
            }
        } else if prose.last().is_some_and(|l| !l.is_empty()) {
            prose.push(String::new());
        }
    }
    snippets
}
