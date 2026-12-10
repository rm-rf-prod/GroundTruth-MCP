//! src/tools/resolve-format.ts: renders resolver matches for gt_resolve_library.

use gt_core::rx::{Rx, fixed};
use gt_core::s16::{U, out, u};
use gt_net::types::{LibraryMatch, MatchSource};
use gt_tools_audit::cat;
use gt_tools_audit::support::text::join;
use gt_utils::port::sanitize_inline;
use serde_json::{Map, Value, json};
use std::sync::LazyLock;
use url::Url;

static URL_REST: LazyLock<Rx> = LazyLock::new(|| fixed(r#"^[^\s<>"'`]+$"#, ""));

/// `sanitizeInline(text, max)` as code units.
fn inline(text: &str, max: Option<f64>) -> Result<U, String> {
    let flat = sanitize_inline(text.to_owned(), max)?;
    gt_core::js::string_units(&flat)
        .ok_or_else(|| "sanitizeInline did not return a string".to_owned())
}

fn source_name(source: MatchSource) -> &'static str {
    match source {
        MatchSource::Registry => "registry",
        MatchSource::Npm => "npm",
        MatchSource::Pypi => "pypi",
        MatchSource::Github => "github",
        MatchSource::Crates => "crates",
        MatchSource::Go => "go",
    }
}

/// Render resolver matches, or an actionable message when nothing matched.
pub fn format_results(matches: &[LibraryMatch]) -> Result<U, String> {
    if matches.is_empty() {
        return Ok(u(&[
            "No libraries found matching that name.",
            "",
            "**What to try next:**",
            "- Check spelling and try common aliases (e.g. 'nextjs' instead of 'next.js')",
            "- Use gt_search for a freeform query (works for any topic, not just libraries)",
            "- Provide a direct docs URL to gt_get_docs (e.g. 'https://docs.example.com')",
            "- Try the npm/PyPI package name if this is a less-known library",
        ]
        .join("\n")));
    }
    let n = matches.len();
    let mut lines: Vec<U> = vec![
        cat!("Found ", n, " result", if n > 1 { "s" } else { "" }, "."),
        U::new(),
        u("Pass the ID to gt_best_practices or gt_get_docs."),
        U::new(),
    ];
    for m in matches {
        lines.push(cat!("### ", m.name.as_str()));
        lines.push(cat!("- **ID**: `", m.id.as_str(), "`"));
        if !m.description.is_empty() {
            lines.push(cat!("- **Description**: ", inline(&m.description, None)?));
        }
        lines.push(cat!("- **Docs**: ", inline(&m.docs_url, None)?));
        if let Some(url) = m.llms_full_txt_url.as_deref().filter(|v| !v.is_empty()) {
            lines.push(cat!("- **LLMs-full.txt**: ", url));
        }
        if let Some(url) = m.llms_txt_url.as_deref().filter(|v| !v.is_empty()) {
            lines.push(cat!("- **LLMs.txt**: ", url));
        }
        if let Some(url) = m.github_url.as_deref().filter(|v| !v.is_empty()) {
            lines.push(cat!("- **GitHub**: ", inline(url, None)?));
        }
        lines.push(cat!("- **Source**: ", source_name(m.source)));
        lines.push(U::new());
    }
    Ok(join(&lines, "\n"))
}

/// What follows the scheme of `/^https?:\/\//i`, compared as ASCII: V8 does not fold U+017F into "s" under /i.
fn after_scheme(v: &str) -> Option<&str> {
    ["http://", "https://"].iter().find_map(|scheme| {
        let head = v.get(..scheme.len())?;
        head.eq_ignore_ascii_case(scheme)
            .then(|| &v[scheme.len()..])
    })
}

/// Plain http(s) URLs only (`/^https?:\/\/[^\s<>"'`]+$/i`): package metadata can carry javascript:, file: or multi-line
/// values.
fn http_url(url: Option<&str>) -> Option<&str> {
    url.filter(|v| after_scheme(v).is_some_and(|r| URL_REST.test(&u(r))) && Url::parse(v).is_ok())
}

/// A match safe to return as structured data (the JS object, keys in the interface's order): publisher text
/// flattened and redacted, URLs checked, an unusable optional URL left out.
pub fn safe_match(m: &LibraryMatch) -> Result<Value, String> {
    let mut safe = Map::new();
    let mut put = |key: &str, value: Value| {
        safe.insert(key.to_owned(), value);
    };
    put("id", json!(m.id));
    put("name", out(&inline(&m.name, Some(100.0))?));
    put("description", out(&inline(&m.description, None)?));
    put("docsUrl", json!(http_url(Some(&m.docs_url)).unwrap_or("")));
    for (key, url) in [
        ("llmsTxtUrl", &m.llms_txt_url),
        ("llmsFullTxtUrl", &m.llms_full_txt_url),
        ("githubUrl", &m.github_url),
    ] {
        if let Some(good) = http_url(url.as_deref()) {
            put(key, json!(good));
        }
    }
    put(
        "score",
        if m.score.fract() == 0.0 {
            json!(m.score as i64)
        } else {
            json!(m.score)
        },
    );
    put("source", json!(source_name(m.source)));
    Ok(Value::Object(safe))
}
