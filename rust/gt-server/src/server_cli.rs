//! Port of `src/server/cli.ts`: the help text and the one-shot flags (`--version`, `--health`, `--routing-table`, `--help`).

use gt_net::constants::{SERVER_NAME, SERVER_VERSION, TOOL_COUNT};
use gt_net::json_out::stringify;
use serde_json::json;

use crate::cli::commands::COMMANDS;
use crate::host::Host;

/// Every variable read anywhere; config validates the numeric ones at startup.
const ENV: [(&str, &str); 26] = [
    ("GT_HTTP_PORT", "Serve MCP over Streamable HTTP on this port instead of stdio"),
    ("GT_HTTP_HOST", "HTTP bind address (default 127.0.0.1; any other needs GT_AUTH_TOKEN)"),
    ("GT_HTTP_ALLOWED_HOSTS", "Comma-separated extra Host/Origin values the HTTP server accepts"),
    ("GT_HTTP_STATEFUL", "Set =1 for a session per client, for 2025-era HTTP clients"),
    ("GT_AUTH_TOKEN", "Bearer token required on /mcp, /health and /metrics"),
    ("GT_GITHUB_TOKEN", "GitHub API token: 5000 req/h instead of 60, enables gt_examples code search"),
    ("GT_JINA_API_KEY", "Jina Reader key, lifts page rendering off the anonymous rate limit"),
    ("GT_CACHE_DIR", "Disk cache directory (default ~/.gt-mcp-cache)"),
    ("GT_CACHE_TTL_MS", "Default cache lifetime (default 1800000)"),
    ("GT_SWR_STALE_TTL_MS", "How long past expiry a cached page may still be served (default 3600000)"),
    ("GT_TOKEN_LIMIT", "Default answer size in tokens (default 8000)"),
    ("GT_MAX_TOKEN_LIMIT", "Largest tokens value a call may ask for (default 20000)"),
    ("GT_TOOL_TIMEOUT_MS", "Deadline per tool call (default 55000)"),
    ("GT_FETCH_TIMEOUT_MS", "Timeout per outbound HTTP request (default 15000)"),
    ("GT_MAX_CONCURRENT_FETCHES", "Outbound requests in flight at once (default 12)"),
    ("GT_CONCURRENCY", "Parallel library fetches in gt_auto_scan (default 8, max 12)"),
    ("GT_DEEP_FETCH_MAX_PAGES", "Linked pages read when the first page misses the topic (default 8)"),
    ("GT_DEEP_FETCH_RELEVANCE_THRESHOLD", "First-page topic relevance, 0-1, that skips the deep fetch (default 0.3)"),
    ("GT_DEEP_FETCH_TIMEOUT_MS", "Time budget for one deep fetch (default 25000)"),
    ("GT_CIRCUIT_BREAKER_THRESHOLD", "Consecutive failures before a host is skipped (default 3)"),
    ("GT_CIRCUIT_BREAKER_RESET_MS", "How long a failing host is skipped (default 60000)"),
    ("GT_LOG_FORMAT", "text|json (default text)"),
    ("GT_LOG_LEVEL", "debug|info|warn|error (commands default to warn)"),
    ("GT_NO_UPDATE_CHECK", "Set =1 to skip the npm registry update check and its notice"),
    ("GT_NO_WATERMARK", "Set =1 to drop the notice line and invisible watermark"),
    ("NODE_DISABLE_COMPILE_CACHE", "Set =1 to skip the on-disk compile cache"),
];

fn pad(s: &str, width: usize) -> String {
    format!("{s}{}", " ".repeat(width.saturating_sub(s.encode_utf16().count())))
}

fn command_lines() -> Vec<String> {
    let mut rows: Vec<[String; 3]> = COMMANDS
        .iter()
        .map(|c| {
            let names: Vec<&str> = std::iter::once(c.name).chain(c.aliases.iter().copied()).collect();
            let args: Vec<String> =
                c.positionals.iter().map(|p| p.strip_prefix("...").map_or(format!("<{p}>"), |k| format!("<{k}...>"))).collect();
            [names.join(", "), args.join(" "), c.tool.to_string()]
        })
        .collect();
    for (a, b, c) in [
        ("tools", "[--json]", "list tools and their arguments"),
        ("call", "<tool> [<json>|-] [--json]", "call any tool with JSON arguments"),
        ("help", "[command]", "flags generated from the tool's schema"),
    ] {
        rows.push([a.into(), b.into(), c.into()]);
    }
    let w = |i: usize| rows.iter().map(|r| r[i].encode_utf16().count()).max().unwrap_or(0);
    let (w0, w1) = (w(0), w(1));
    rows.iter().map(|[a, b, c]| format!("  {}  {}  {c}", pad(a, w0), pad(b, w1))).collect()
}

fn env_lines() -> Vec<String> {
    let width = ENV.iter().map(|(n, _)| n.len()).max().unwrap_or(0);
    ENV.iter().map(|(name, meaning)| format!("  {}  {meaning}", pad(name, width))).collect()
}

pub fn help_text() -> String {
    let mut lines: Vec<String> = vec![
        format!("{SERVER_NAME} v{SERVER_VERSION}"),
        String::new(),
        "Usage:".into(),
        "  gt-mcp [flags]                     Run the MCP server (stdio, or HTTP with GT_HTTP_PORT)".into(),
        "  gt-mcp <command> [args] [flags]    Run one tool and print its result".into(),
        String::new(),
        "Commands:".into(),
    ];
    lines.extend(command_lines());
    lines.extend(
        [
            "",
            "Command flags:",
            "  --json            Print the full CallToolResult as JSON",
            "  --help, -h        Show the command's flags",
            "  Exit codes: 0 ok, 1 tool error, 2 usage error",
            "",
            "Flags:",
            "  --version, -v     Print version and exit",
            "  --health          Print health JSON and exit",
            "  --routing-table   Print trigger-phrase routing table and exit",
            "  --help, -h        Print this help",
            "",
            "Environment:",
        ]
        .map(String::from),
    );
    lines.extend(env_lines());
    lines.extend(["".into(), "Without a command or flag, runs as MCP server via stdio.".into(), String::new()]);
    lines.join("\n")
}

/// The text a one-shot flag prints before the process exits 0, or None when no flag matched.
pub fn handle_cli_flags(host: &dyn Host, args: &[String]) -> Option<String> {
    let has = |a: &str, b: &str| args.iter().any(|x| x == a || x == b);
    if has("--version", "-v") {
        return Some(format!("{SERVER_NAME} v{SERVER_VERSION}\n"));
    }
    if args.iter().any(|x| x == "--health") {
        let health = json!({
            "status": "ok",
            "name": SERVER_NAME,
            "version": SERVER_VERSION,
            "installId": host.install_id(),
            "tools": TOOL_COUNT,
            "registryEntries": gt_registry::entries().len(),
            "node": NATIVE_RUNTIME,
        });
        return Some(format!("{}\n", stringify(&health)));
    }
    if args.iter().any(|x| x == "--routing-table") {
        return Some(format!("{}\n", host.routing_table()));
    }
    if has("--help", "-h") {
        return Some(help_text());
    }
    None
}

/// `process.version` in the original; a native binary has no Node runtime.
pub const NATIVE_RUNTIME: &str = "native";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_matches_original_layout() {
        // The recording holds the version the original reported then.
        let recorded = include_str!("../../app-cases/help.stdout").replace("8.1.1", SERVER_VERSION);
        assert_eq!(help_text(), recorded);
    }
}
