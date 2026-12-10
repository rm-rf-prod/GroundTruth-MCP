//! `src/tools/resolve-format.ts`: resolver matches as text and as safe structured data. The matches come from the
//! caller with any `source` and `score`, so the objects are read as JS reads them.

use super::jsv::{items, length, printed, template, truthy, undef};
use gt_core::js;
use gt_core::jsval::{prop, type_error};
use gt_core::s16::{self, U};
use gt_net::types::{LibraryMatch, MatchSource};
use gt_tools_audit::cat;
use gt_tools_audit::support::text::join;
use serde_json::{Map, Value};

const NONE_FOUND: &str = "No libraries found matching that name.\n\n**What to try next:**\n- Check spelling and try common aliases (e.g. 'nextjs' instead of 'next.js')\n- Use gt_search for a freeform query (works for any topic, not just libraries)\n- Provide a direct docs URL to gt_get_docs (e.g. 'https://docs.example.com')\n- Try the npm/PyPI package name if this is a less-known library";

/// `sanitizeInline(v, max)`: the text must be a string.
fn inline(v: Option<&Value>, max: Option<f64>) -> Result<U, String> {
    let text = match v {
        Some(Value::String(text)) => text.clone(),
        None => {
            return Err(type_error(
                "Cannot read properties of undefined (reading 'length')",
            ));
        }
        Some(Value::Null) => {
            return Err(type_error(
                "Cannot read properties of null (reading 'length')",
            ));
        }
        Some(_) => return Err(type_error("text.replace is not a function")),
    };
    let flat = gt_utils::port::sanitize_inline(text, max)?;
    js::string_units(&flat).ok_or_else(|| "sanitizeInline did not return a string".to_owned())
}

/// Port of `formatResults` (`src/tools/resolve-format.ts:5`).
pub fn format_results(matches: Value) -> Result<String, String> {
    let count = length(Some(&matches))?;
    if count == Some(0.0) {
        return Ok(NONE_FOUND.to_owned());
    }
    let shown = count.map(js::number);
    let plural = if count.is_some_and(|n| n > 1.0) {
        "s"
    } else {
        ""
    };
    let mut lines: Vec<U> = vec![
        cat!("Found ", template(shown.as_ref()), " result", plural, "."),
        U::new(),
        cat!("Pass the ID to gt_best_practices or gt_get_docs."),
        U::new(),
    ];
    for m in items(Some(&matches), "matches")? {
        lines.push(cat!("### ", printed(&m, "name")?));
        lines.push(cat!("- **ID**: `", printed(&m, "id")?, "`"));
        if truthy(prop(&m, "description")?) {
            lines.push(cat!(
                "- **Description**: ",
                inline(prop(&m, "description")?, None)?
            ));
        }
        lines.push(cat!("- **Docs**: ", inline(prop(&m, "docsUrl")?, None)?));
        if truthy(prop(&m, "llmsFullTxtUrl")?) {
            lines.push(cat!(
                "- **LLMs-full.txt**: ",
                printed(&m, "llmsFullTxtUrl")?
            ));
        }
        if truthy(prop(&m, "llmsTxtUrl")?) {
            lines.push(cat!("- **LLMs.txt**: ", printed(&m, "llmsTxtUrl")?));
        }
        if truthy(prop(&m, "githubUrl")?) {
            lines.push(cat!(
                "- **GitHub**: ",
                inline(prop(&m, "githubUrl")?, None)?
            ));
        }
        lines.push(cat!("- **Source**: ", printed(&m, "source")?));
        lines.push(U::new());
    }
    Ok(s16::string(&join(&lines, "\n")))
}

/// `httpUrl(u)`: the URL when it is a plain http(s) URL, decided by the logic crate's own check on a match that
/// carries nothing else.
fn http_url(url: Option<&Value>) -> Result<Option<String>, String> {
    let Some(Value::String(url)) = url.filter(|v| truthy(Some(v))) else {
        return Ok(None);
    };
    let probe = LibraryMatch {
        id: String::new(),
        name: String::new(),
        description: String::new(),
        docs_url: url.clone(),
        llms_txt_url: None,
        llms_full_txt_url: None,
        github_url: None,
        score: 0.0,
        source: MatchSource::Registry,
    };
    let safe = gt_tools_docs::resolve_format::safe_match(&probe)?;
    Ok(safe["docsUrl"]
        .as_str()
        .filter(|s| s == url)
        .map(str::to_owned))
}

/// Port of `safeMatch` (`src/tools/resolve-format.ts:45`).
pub fn safe_match(m: Value) -> Result<Value, String> {
    let name = inline(prop(&m, "name")?, Some(100.0))?;
    let description = inline(prop(&m, "description")?, None)?;
    let docs = http_url(prop(&m, "docsUrl")?)?;
    let (llms, github) = (
        http_url(prop(&m, "llmsTxtUrl")?)?,
        http_url(prop(&m, "githubUrl")?)?,
    );
    let full = http_url(prop(&m, "llmsFullTxtUrl")?)?;
    let mut safe: Map<String, Value> = m.as_object().cloned().unwrap_or_default();
    let mut put = |key: &str, value: Value| {
        safe.insert(key.to_owned(), value);
    };
    put("name", s16::out(&name));
    put("description", s16::out(&description));
    put("docsUrl", Value::String(docs.unwrap_or_default()));
    put("llmsTxtUrl", llms.map_or_else(undef, Value::String));
    put("githubUrl", github.map_or_else(undef, Value::String));
    match full {
        Some(full) => put("llmsFullTxtUrl", Value::String(full)),
        None => {
            safe.shift_remove("llmsFullTxtUrl");
        }
    }
    Ok(Value::Object(safe))
}
