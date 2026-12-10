//! Port of `src/cli/run.ts`: run one CLI command and return its exit code and output.
//! It never exits the process, so it stays testable.

use std::sync::Arc;

use serde_json::{Map, Value, json};

use super::args::{CliError, StdinFn, build_input};
use super::commands::{find_command, is_meta};
use super::flush::flush_disk_writes;
use super::pretty::pretty;
use super::render::{exit_code, render_result, render_tool_help, render_tools};
use super::session::Session;
use crate::host::Host;
use crate::parse_args::{Config, Kind, Opt, parse_args};
use crate::server_cli::help_text;
use crate::v8json;

#[derive(Debug, Clone, PartialEq)]
pub struct CliResult {
    pub code: i32,
    pub out: String,
    pub err: String,
}

fn ok(out: String) -> CliResult {
    CliResult { code: 0, out, err: String::new() }
}

fn usage<T>(m: impl Into<String>) -> Result<T, CliError> {
    Err(CliError::Usage(m.into()))
}

fn json_flag() -> Vec<Opt> {
    vec![Opt { name: "json".into(), short: None, kind: Kind::Bool }]
}

async fn invoke(session: &Session, name: &str, args: Map<String, Value>, json: bool) -> CliResult {
    let (result, code) = match session.call(name, Value::Object(args)).await {
        Ok(result) => {
            let code = exit_code(&result);
            (result, code)
        }
        Err(e) => (json!({"content": [{"type": "text", "text": e.message}], "isError": true}), if e.code == -32602 { 2 } else { 1 }),
    };
    if json || code == 0 {
        return CliResult { code, out: render_result(&result, json), err: String::new() };
    }
    CliResult { code, out: String::new(), err: format!("gt-mcp: {}", render_result(&result, false)) }
}

async fn call(session: &Session, argv: &[String], stdin: &StdinFn) -> Result<CliResult, CliError> {
    let options = json_flag();
    let cfg = Config { options: &options, allow_positionals: true, allow_negative: false };
    let parsed = parse_args(argv, &cfg).map_err(CliError::Usage)?;
    let (Some(name), None) = (parsed.positionals.first(), parsed.positionals.get(2)) else {
        return usage("usage: gt-mcp call <tool> [<json>|-] [--json]");
    };
    let payload = parsed.positionals.get(1).map_or("{}", String::as_str);
    let text = if payload == "-" { stdin().await? } else { payload.to_string() };
    v8json::check(&text).map_err(|m| CliError::Usage(format!("arguments are not valid JSON: {m}")))?;
    let args = serde_json::from_str::<Value>(&text).map_err(|e| CliError::Usage(format!("arguments are not valid JSON: {e}")))?;
    let Value::Object(args) = args else {
        return usage("arguments must be a JSON object");
    };
    let tool = find_command(name).map_or(name.as_str(), |c| c.tool);
    Ok(invoke(session, tool, args, parsed.values.get("json") == Some(&Value::Bool(true))).await)
}

async fn dispatch(session: &Session, word: &str, rest: &[String], stdin: &StdinFn) -> Result<CliResult, CliError> {
    if word == "call" {
        return call(session, rest, stdin).await;
    }
    if word == "tools" {
        let options = json_flag();
        let cfg = Config { options: &options, allow_positionals: false, allow_negative: false };
        let parsed = parse_args(rest, &cfg).map_err(CliError::Usage)?;
        let json = parsed.values.get("json") == Some(&Value::Bool(true));
        return Ok(ok(if json { format!("{}\n", pretty(&json!({"tools": session.tools}))) } else { render_tools(&session.tools) }));
    }
    let Some(cmd) = find_command(word) else {
        return usage(format!("unknown command '{word}'; run 'gt-mcp --help'"));
    };
    let Some(tool) = session.tools.iter().find(|t| t["name"] == cmd.tool) else {
        return Err(CliError::Other(format!("tool {} is not registered", cmd.tool)));
    };
    let input = build_input(cmd, tool, rest, stdin).await?;
    if input.help {
        return Ok(ok(render_tool_help(cmd, tool)));
    }
    Ok(invoke(session, cmd.tool, input.args, input.json).await)
}

async fn command(host: Arc<dyn Host>, word: &str, rest: &[String], stdin: &StdinFn) -> Result<CliResult, CliError> {
    if !is_meta(word) && find_command(word).is_none() {
        return usage(format!("unknown command '{word}'; run 'gt-mcp --help'"));
    }
    let session = Session::open(host).await.map_err(|e| CliError::Other(e.message))?;
    let result = dispatch(&session, word, rest, stdin).await;
    flush_disk_writes(std::time::Duration::from_secs(2)).await;
    result
}

/// `help <topic>` is the topic's own `--help`.
pub async fn run_cli(host: Arc<dyn Host>, argv: &[String], stdin: &StdinFn) -> CliResult {
    let mut argv: Vec<String> = argv.to_vec();
    if argv.first().map(String::as_str).unwrap_or("help") == "help" {
        match argv.get(1) {
            Some(topic) if !is_meta(topic) => argv = vec![topic.clone(), "--help".into()],
            _ => return ok(help_text()),
        }
    }
    let (word, rest) = argv.split_first().map_or(("help", &[][..]), |(w, r)| (w.as_str(), r));
    match command(host, word, rest, stdin).await {
        Ok(result) => result,
        Err(e) => CliResult {
            code: if matches!(e, CliError::Usage(_)) { 2 } else { 1 },
            out: String::new(),
            err: format!("gt-mcp: {}\n", e.message()),
        },
    }
}
