//! Port of `src/cli/render.ts`: what the one-shot CLI prints for a result, a tool's help and the tool list.

use gt_net::json_out::stringify;
use serde_json::Value;

use super::args::{flag_name, schema_props};
use super::commands::{Command, find_command};
use super::pretty::pretty;
use super::text::{collapse_spaces, columns, first_sentence, indent};

fn text_of(result: &Value) -> String {
    let items = result["content"].as_array().map(Vec::as_slice).unwrap_or_default();
    let parts: Vec<String> = items
        .iter()
        .map(|item| match item["type"].as_str() {
            Some("text") => item["text"].as_str().unwrap_or_default().to_string(),
            other => format!("[{} content omitted; use --json]", other.unwrap_or("undefined")),
        })
        .collect();
    parts.join("\n\n")
}

/// `^(Input validation error|Invalid arguments for tool)\b`.
fn is_invalid_input(text: &str) -> bool {
    ["Input validation error", "Invalid arguments for tool"]
        .iter()
        .any(|p| text.strip_prefix(p).is_some_and(|rest| !rest.chars().next().is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')))
}

/// 0 success (honest misses included), 2 rejected input, 1 any other tool error.
pub fn exit_code(result: &Value) -> i32 {
    if result["isError"] != Value::Bool(true) {
        return 0;
    }
    if is_invalid_input(&text_of(result)) { 2 } else { 1 }
}

/// --json prints the whole CallToolResult: structuredContent alone drops the docs text.
pub fn render_result(result: &Value, json: bool) -> String {
    if json { format!("{}\n", pretty(result)) } else { format!("{}\n", text_of(result)) }
}

fn usage_of(cmd: &Command, tool: &Value) -> String {
    let required = required_keys(tool);
    let labels: Vec<String> = cmd
        .positionals
        .iter()
        .map(|spec| {
            let many = spec.starts_with("...");
            let key = spec.strip_prefix("...").unwrap_or(spec);
            let label = format!("{key}{}", if many { "..." } else { "" });
            if required.contains(&key) { format!("<{label}>") } else { format!("[{label}]") }
        })
        .collect();
    labels.join(" ")
}

fn required_keys(tool: &Value) -> Vec<&str> {
    tool["inputSchema"]["required"].as_array().into_iter().flatten().filter_map(Value::as_str).collect()
}

fn flag_line(key: &str, p: &Value, required: bool) -> [String; 2] {
    let ty = p["type"].as_str().unwrap_or("string");
    let flag = if ty == "boolean" { format!("--[no-]{}", flag_name(key)) } else { format!("--{} <{ty}>", flag_name(key)) };
    let mut notes: Vec<String> = Vec::new();
    if required {
        notes.push("required".into());
    }
    if !p["default"].is_null() {
        notes.push(format!("default {}", stringify(&p["default"])));
    }
    let bound = |k: &str| {
        if p[k].is_null() { String::new() } else { stringify(&p[k]) }
    };
    if !p["minimum"].is_null() || !p["maximum"].is_null() {
        notes.push(format!("{}-{}", bound("minimum"), bound("maximum")));
    }
    if ty == "array" {
        notes.push("repeat or comma-separate".into());
    }
    let desc = first_sentence(p["description"].as_str().unwrap_or_default());
    let tail = if notes.is_empty() { String::new() } else { format!("({})", notes.join(", ")) };
    let joined: Vec<String> = [desc, tail].into_iter().filter(|s| !s.is_empty()).collect();
    [flag, joined.join(" ")]
}

pub fn render_tool_help(cmd: &Command, tool: &Value) -> String {
    let required = required_keys(tool);
    let mut rows: Vec<Vec<String>> =
        schema_props(tool).into_iter().map(|(k, p)| flag_line(k, p, required.contains(&k.as_str())).to_vec()).collect();
    rows.push(vec!["--json".into(), "Print the full CallToolResult as JSON".into()]);
    rows.push(vec!["--help, -h".into(), "Show this help".into()]);
    let tool_name = tool["name"].as_str().unwrap_or_default();
    let aliases = if cmd.aliases.is_empty() {
        format!("\nAlias: {}", cmd.tool)
    } else {
        format!("\nAliases: {}, {}", cmd.aliases.join(", "), cmd.tool)
    };
    let title = tool["title"].as_str().unwrap_or(tool_name);
    [
        collapse_spaces(&format!("usage: gt-mcp {} {} [flags]", cmd.name, usage_of(cmd, tool))),
        String::new(),
        format!("{title} ({tool_name}){aliases}"),
        String::new(),
        "Flags:".into(),
        indent(&columns(&rows), "  "),
        String::new(),
        "A '-' value reads stdin. Exit codes: 0 ok, 1 tool error, 2 usage error.".into(),
        String::new(),
    ]
    .join("\n")
}

pub fn render_tools(tools: &[Value]) -> String {
    let mut rows: Vec<Vec<String>> = vec![["COMMAND", "TOOL", "ARGUMENTS", "TITLE"].iter().map(|s| s.to_string()).collect()];
    for t in tools {
        let name = t["name"].as_str().unwrap_or_default();
        let cmd = find_command(name);
        rows.push(vec![
            cmd.map_or("-", |c| c.name).to_string(),
            name.to_string(),
            cmd.map(|c| usage_of(c, t)).unwrap_or_default(),
            t["title"].as_str().unwrap_or_default().to_string(),
        ]);
    }
    format!("{}\n", columns(&rows))
}
