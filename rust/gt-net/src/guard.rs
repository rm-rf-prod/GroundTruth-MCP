//! The parts of `src/utils/guard.ts` the fetch layer needs: `assertPublicUrl`, `withToolTimeout` and
//! a request id. The call signal itself lives in `call_signal`.

use crate::call_signal::{current_call_signal, run_with_call_signal};
use crate::clock::timer_duration;
use crate::constants::tool_timeout_ms;
use crate::logger::{LogEntry, log};
use crate::ssrf::{is_ip, is_ipv4};
use crate::ssrf_policy::{is_blocked_for_fetch, is_blocked_policy_str};
use gt_core::rx::{Rx, fixed};
use gt_core::s16;
use std::future::Future;
use std::net::IpAddr;
use std::str::FromStr;
use std::sync::LazyLock;

static PRIVATE_NAMES: LazyLock<Vec<Rx>> = LazyLock::new(|| {
    [
        r"^127\.",
        r"^10\.",
        r"^172\.(1[6-9]|2\d|3[01])\.",
        r"^192\.168\.",
        r"^169\.254\.",
        r"^0\.",
        r"^0{0,4}:0{0,4}:0{0,4}:0{0,4}:0{0,4}:0{0,4}:0{0,4}:0{0,1}1$",
    ]
    .iter()
    .map(|source| fixed(source, ""))
    .chain(
        [
            r"^fc[0-9a-f]{2}:",
            r"^fe[89ab][0-9a-f]:",
            r"^::ffff:",
            r"^ff[0-9a-f]{2}:",
        ]
        .iter()
        .map(|source| fixed(source, "i")),
    )
    .collect()
});

fn literal_blocked(host: &str) -> bool {
    match IpAddr::from_str(host) {
        Ok(ip) if is_ipv4(host) || !host.contains('%') => is_blocked_for_fetch(ip),
        _ => is_blocked_policy_str(host),
    }
}

/// `assertPublicUrl`: an http(s) URL whose host is not private or internal. IP literals are held to
/// the full address policy, since no DNS lookup will ever see them.
pub fn assert_public_url(url: &str) -> Result<(), String> {
    let parsed = url::Url::parse(url).map_err(|_| format!("Invalid URL: {url}"))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(format!("Unsupported URL protocol: {}:", parsed.scheme()));
    }
    let host = parsed.host_str().unwrap_or("").to_lowercase();
    let host = host.strip_prefix('[').unwrap_or(&host);
    let host = host.strip_suffix(']').unwrap_or(host);
    let refuse = || Err(format!("Private/internal URL not allowed: {host}"));
    if is_ip(host) != 0 {
        return if literal_blocked(host) {
            refuse()
        } else {
            Ok(())
        };
    }
    let units = s16::u(host);
    let name = host.strip_suffix('.').unwrap_or(host);
    let private = matches!(name, "localhost" | "0.0.0.0" | "::1" | "::")
        || [".local", ".localhost", ".internal"]
            .iter()
            .any(|s| name.ends_with(s))
        || PRIVATE_NAMES.iter().any(|re| re.test(&units));
    if private { refuse() } else { Ok(()) }
}

/// `generateRequestId`: four random bytes as hex.
pub fn generate_request_id() -> String {
    let mut bytes = [0u8; 4];
    // A failing system RNG leaves zeros: the id only correlates log lines.
    let _ = getrandom::fill(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// `withToolTimeout`: the work keeps running after the timeout, as the original's promise does; only
/// the caller stops waiting and gets `fallback`.
pub async fn with_tool_timeout<T, F, Fut>(f: F, fallback: T, ms: Option<f64>) -> T
where
    T: Send + 'static,
    F: FnOnce() -> Fut,
    Fut: Future<Output = T> + Send + 'static,
{
    let signal = current_call_signal();
    let work = f();
    let mut task = tokio::spawn(async move {
        match signal {
            Some(signal) => run_with_call_signal(signal, work).await,
            None => work.await,
        }
    });
    let wait = timer_duration(ms.unwrap_or_else(tool_timeout_ms));
    match tokio::time::timeout(wait, &mut task).await {
        Ok(Ok(value)) => value,
        Ok(Err(err)) => {
            log(LogEntry::error("withToolTimeout.task_failed").field("error", err.to_string()));
            fallback
        }
        Err(_) => fallback,
    }
}
