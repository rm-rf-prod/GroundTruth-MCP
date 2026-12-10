//! Port of `src/cli/args.ts`: argv to tool arguments, one `--kebab-case` flag per schema property.

use std::future::Future;
use std::pin::Pin;

use serde_json::{Map, Value};

use super::commands::Command;
use crate::parse_args::{Config, Kind, Opt, parse_args};

/// A problem with how the command was invoked: exit code 2.
#[derive(Debug, Clone, PartialEq)]
pub enum CliError {
    Usage(String),
    Other(String),
}

impl CliError {
    pub fn message(&self) -> &str {
        match self {
            CliError::Usage(m) | CliError::Other(m) => m,
        }
    }
}

pub struct ParsedInput {
    pub args: Map<String, Value>,
    pub json: bool,
    pub help: bool,
}

pub type StdinFuture = Pin<Box<dyn Future<Output = Result<String, CliError>> + Send>>;
pub type StdinFn = dyn Fn() -> StdinFuture + Send + Sync;

fn usage<T>(m: impl Into<String>) -> Result<T, CliError> {
    Err(CliError::Usage(m.into()))
}

pub fn schema_props(tool: &Value) -> Vec<(&String, &Value)> {
    tool["inputSchema"]["properties"].as_object().map(|m| m.iter().collect()).unwrap_or_default()
}

/// `key.replace(/[A-Z]/g, c => "-" + c.toLowerCase())`.
pub fn flag_name(key: &str) -> String {
    key.chars().fold(String::new(), |mut s, c| {
        if c.is_ascii_uppercase() {
            s.push('-');
        }
        s.push(c.to_ascii_lowercase());
        s
    })
}

fn to_number(raw: &str, key: &str, integer: bool) -> Result<Value, CliError> {
    let n = gt_core::jsnum::to_number(raw);
    let ok = !raw.trim().is_empty() && if integer { n.is_finite() && n.fract() == 0.0 } else { n.is_finite() };
    if !ok {
        return usage(format!("--{} expects {}, got '{raw}'", flag_name(key), if integer { "an integer" } else { "a number" }));
    }
    Ok(if n.fract() == 0.0 && n.abs() < 9e15 { Value::from(n as i64) } else { Value::from(n) })
}

async fn text(v: &str, used: &mut bool, stdin: &StdinFn) -> Result<String, CliError> {
    if v != "-" {
        return Ok(v.to_string());
    }
    if *used {
        return usage("'-' (stdin) may be used once");
    }
    *used = true;
    Ok(stdin().await?.trim_end().to_string())
}

fn type_of(tool: &Value, key: &str) -> Option<String> {
    tool["inputSchema"]["properties"][key]["type"].as_str().map(String::from)
}

pub async fn build_input(cmd: &Command, tool: &Value, argv: &[String], stdin: &StdinFn) -> Result<ParsedInput, CliError> {
    let props = schema_props(tool);
    let mut options =
        vec![Opt { name: "json".into(), short: None, kind: Kind::Bool }, Opt { name: "help".into(), short: Some('h'), kind: Kind::Bool }];
    for (key, p) in &props {
        let kind = match p["type"].as_str() {
            Some("boolean") => Kind::Bool,
            Some("array") => Kind::StrMulti,
            _ => Kind::Str,
        };
        options.push(Opt { name: flag_name(key), short: None, kind });
    }
    let cfg = Config { options: &options, allow_positionals: true, allow_negative: true };
    let parsed = parse_args(argv, &cfg).map_err(CliError::Usage)?;
    if parsed.values.get("help") == Some(&Value::Bool(true)) {
        return Ok(ParsedInput { args: Map::new(), json: false, help: true });
    }
    let mut used = false;
    let mut args = Map::new();
    for (key, p) in &props {
        let Some(raw) = parsed.values.get(&flag_name(key)) else {
            continue;
        };
        let value = match (raw, p["type"].as_str()) {
            (Value::Array(items), _) => {
                let parts = items.iter().filter_map(Value::as_str).flat_map(|s| s.split(',')).map(|s| s.trim().to_string());
                Value::Array(parts.filter(|s| !s.is_empty()).map(Value::String).collect())
            }
            (Value::Bool(b), _) => Value::Bool(*b),
            (Value::String(s), Some(t @ ("integer" | "number"))) => to_number(s, key, t == "integer")?,
            (Value::String(s), _) => Value::String(text(s, &mut used, stdin).await?),
            _ => continue,
        };
        args.insert((*key).clone(), value);
    }
    let mut rest: Vec<String> = parsed.positionals.clone();
    for spec in cmd.positionals {
        if rest.is_empty() {
            break;
        }
        let many = spec.starts_with("...");
        let key = spec.strip_prefix("...").unwrap_or(spec);
        if args.contains_key(key) {
            return usage(format!("<{key}> given both as argument and as --{}", flag_name(key)));
        }
        let taken: Vec<String> = if many { std::mem::take(&mut rest) } else { rest.drain(..1).collect() };
        let value = match type_of(tool, key).as_deref() {
            Some("array") => Value::Array(taken.into_iter().map(Value::String).collect()),
            Some(t @ ("integer" | "number")) => to_number(&taken.join(" "), key, t == "integer")?,
            _ => Value::String(text(&taken.join(" "), &mut used, stdin).await?),
        };
        args.insert(key.to_string(), value);
    }
    if let Some(extra) = rest.first() {
        return usage(format!("unexpected argument '{extra}'"));
    }
    for key in tool["inputSchema"]["required"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        if !args.contains_key(key) {
            return usage(format!("missing <{key}>; see 'gt-mcp {} --help'", cmd.name));
        }
    }
    Ok(ParsedInput { args, json: parsed.values.get("json") == Some(&Value::Bool(true)), help: false })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kebab_case() {
        assert_eq!(flag_name("libraryId"), "library-id");
        assert_eq!(flag_name("fromVersion"), "from-version");
        assert_eq!(flag_name("a"), "a");
    }
}
