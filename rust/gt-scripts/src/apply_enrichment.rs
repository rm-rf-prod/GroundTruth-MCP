//! scripts/apply-enrichment.mjs: merge bestPracticesPaths and urlPatterns from a JSON file into
//! docs/private/registry.ts, entry by entry, where the entry lacks them.

use crate::env::{Env, Fail, Io, Res};
use crate::error::JsError;
use crate::stat_source::read_error;
use crate::{fs_scan, jsjson, json_parse, jsrepl, safe_path};
use gt_core::rx::{self, Rx};
use gt_core::s16::{self, U, u};
use gt_core::{jsval, utf16};
use serde_json::Value;

const REGISTRY_PATH: &str = "docs/private/registry.ts";

/// Object.entries(value) as (key, data); the String arm is handled by the caller (never has data).
fn entries(v: &Value) -> Result<Vec<(String, Value)>, JsError> {
    match v {
        Value::Null => Err(JsError::type_error(
            "Cannot convert undefined or null to object",
        )),
        Value::Object(_) if jsjson::plain_object(v).is_none() => Ok(Vec::new()),
        Value::Object(m) => Ok(jsjson::own_keys(m)
            .into_iter()
            .map(|k| (k.clone(), m[k.as_str()].clone()))
            .collect()),
        Value::Array(a) => Ok(a
            .iter()
            .enumerate()
            .map(|(i, d)| (i.to_string(), d.clone()))
            .collect()),
        Value::String(s) => Ok(s
            .encode_utf16()
            .enumerate()
            .map(|(i, _)| (i.to_string(), Value::String(String::new())))
            .collect()),
        _ => Ok(Vec::new()),
    }
}

/// `data.key`: undefined unless data is an object holding it.
fn prop<'a>(data: &'a Value, key: &str) -> Result<Option<&'a Value>, JsError> {
    match data {
        Value::Null => Err(read_error("null", key)),
        _ => Ok(jsjson::plain_object(data).and_then(|m| m.get(key))),
    }
}

fn includes(text: &[u16], needle: &str) -> bool {
    utf16::index_of(text, &u(needle), 0).is_some()
}

pub fn run(env: &Env, io: &mut Io, arg: Option<&str>) -> Res<()> {
    let root =
        std::fs::canonicalize(&env.root).map_err(|e| JsError::fs_path(&e, "lstat", &env.root))?;
    let allowed = root.to_string_lossy().into_owned();
    let Some(arg) = arg.filter(|a| !a.is_empty()) else {
        io.error("Usage: gt-scripts apply-enrichment <data.json>");
        return Err(Fail::Exit(1));
    };
    let data_file = match safe_path::safe_resolve_input(&allowed, arg, ".json") {
        Ok(p) => p,
        Err(e) => {
            io.error(&format!("Refusing to read {arg}: {}", e.message));
            return Err(Fail::Exit(1));
        }
    };
    let registry = safe_path::safe_resolve_input(&allowed, REGISTRY_PATH, ".ts")?;
    let enrichments = json_parse::parse(&u(&fs_scan::read_path(&data_file)?))?;
    let mut content = u(&fs_scan::read_path(&registry)?);
    let (mut applied, mut skipped) = (0, 0);
    for (id, data) in entries(&enrichments)? {
        let escaped = s16::string(&rx::escape(&u(&id)));
        let block = format!(r#"(\s*id: "{escaped}",[\s\S]*?)(\n\s*\}},)"#);
        let re = Rx::try_new(&block, "")
            .map_err(|e| JsError::syntax_error(e.trim_start_matches("SyntaxError: ")))?;
        let Some(m) = re.find(&content, 0) else {
            skipped += 1;
            continue;
        };
        let (body, closing) = (
            m.get(&content, 1).unwrap_or(&[]),
            m.get(&content, 2).unwrap_or(&[]),
        );
        let mut additions = String::new();
        for key in ["bestPracticesPaths", "urlPatterns"] {
            let value = prop(&data, key)?;
            if jsval::truthy(value) && !includes(body, key) {
                let json = value.map_or_else(String::new, |v| jsjson::stringify(v, None));
                additions += &format!("\n    {key}: {json},");
            }
        }
        if additions.is_empty() {
            skipped += 1;
            continue;
        }
        let whole: U = content[m.start()..m.end()].to_vec();
        let updated: U = [body, &u(&additions), closing].concat();
        content = jsrepl::replace_str(&content, &whole, &updated);
        applied += 1;
    }
    fs_scan::write_path(&registry, &s16::string(&content))?;
    io.log(&format!("Applied: {applied}, Skipped: {skipped}"));
    Ok(())
}

#[cfg(test)]
#[path = "apply_enrichment_tests.rs"]
mod tests;
