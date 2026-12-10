//! `startHttpServer`: environment, startup refusals and the listener.

use std::future::Future;
use std::sync::Arc;

use gt_net::constants::{SERVER_NAME, SERVER_VERSION};
use gt_net::logger::{LogEntry, log};
use tokio::net::TcpListener;

use super::guards::is_loopback;
use super::server::{App, Options, serve};
use crate::host::Host;

/// `parseInt(value, 10)`: leading whitespace, an optional sign, then digits up to the first other character.
fn parse_int(value: &str) -> Option<i64> {
    let text = value.trim_start();
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let end = digits.find(|c: char| !c.is_ascii_digit()).unwrap_or(digits.len());
    let n: i64 = digits[..end].parse().ok()?;
    Some(if negative { -n } else { n })
}

/// Where the settings come from: the process environment, or a table in tests.
pub type Env<'a> = &'a dyn Fn(&str) -> Option<String>;

fn nonempty(env: Env, name: &str) -> Option<String> {
    env(name).filter(|v| !v.is_empty())
}

fn allowed_hosts(env: Env) -> Vec<String> {
    nonempty(env, "GT_HTTP_ALLOWED_HOSTS").unwrap_or_default().split(',').map(|h| h.trim().to_string()).filter(|h| !h.is_empty()).collect()
}

/// Serve MCP over Streamable HTTP on GT_HTTP_HOST (default 127.0.0.1) and `http_port`; the exit code of the process.
pub async fn run(host: Arc<dyn Host>, http_port: &str, stop: impl Future<Output = ()>) -> i32 {
    run_with(host, http_port, &|name| std::env::var(name).ok(), stop).await
}

pub async fn run_with(host: Arc<dyn Host>, http_port: &str, env: Env<'_>, stop: impl Future<Output = ()>) -> i32 {
    let port = match parse_int(http_port) {
        Some(p) if (1..=65535).contains(&p) => p as u16,
        _ => {
            log(LogEntry::error("Invalid GT_HTTP_PORT -- must be 1-65535").field("value", http_port.to_string()));
            return 1;
        }
    };
    let bind = nonempty(env, "GT_HTTP_HOST").unwrap_or_else(|| "127.0.0.1".into());
    let allowed = allowed_hosts(env);
    let loopback = is_loopback(&bind);
    let token = nonempty(env, "GT_AUTH_TOKEN");
    if token.is_none() {
        if !loopback {
            log(LogEntry::error(&format!(
                "Refusing to listen on {bind} without GT_AUTH_TOKEN -- anyone who can reach this port could use the server as a fetch proxy and run gt_audit/gt_auto_scan on server paths. Set GT_AUTH_TOKEN or bind 127.0.0.1 behind a TLS proxy."
            )));
            return 1;
        }
        log(LogEntry::warn("GT_AUTH_TOKEN is unset -- /mcp, /health and /metrics accept any local caller"));
    }
    // Bound publicly without an allowlist, any Host is legitimate (IPs, proxies); auth is the gate there.
    let allowed_hosts = (loopback || !allowed.is_empty()).then_some(allowed);
    let stateful = env("GT_HTTP_STATEFUL").is_some_and(|v| v == "1");
    let id = host.install_id();
    let app = App::new(host, Options { allowed_hosts, token }, stateful);
    let listener = match TcpListener::bind((bind.as_str(), port)).await {
        Ok(l) => l,
        Err(e) => {
            log(LogEntry::error(&format!("listen {bind}:{port} failed: {e}")));
            return 1;
        }
    };
    log(LogEntry::info(&format!("{SERVER_NAME} v{SERVER_VERSION} running via HTTP on {bind}:{port} [{id}]")));
    serve(listener, app, stop).await;
    0
}

#[cfg(test)]
mod tests {
    use super::parse_int;

    #[test]
    fn parse_int_like_js() {
        assert_eq!(parse_int("8080"), Some(8080));
        assert_eq!(parse_int("  42abc"), Some(42));
        assert_eq!(parse_int("+7"), Some(7));
        assert_eq!(parse_int("-1"), Some(-1));
        assert_eq!(parse_int("abc"), None);
        assert_eq!(parse_int(""), None);
        assert_eq!(parse_int("0x10"), Some(0));
    }
}
