//! What a fetch that cannot reach its host logs: the lines recorded from the original (rust/app-cases) and the
//! lines this crate writes for a refused connection and a name that does not resolve.

use gt_net::config::GtConfig;
use gt_net::http::try_fetch::try_fetch;
use gt_net::logger::{LogEntry, LogSettings, render};
use gt_net::logger_capture::captured_lines;
use std::collections::HashMap;
use std::path::Path;

const PREFIX: &str = "[warn] tryFetch.exhausted url=";
/// The app recording's `fanout` normalizer (rust/app-cases/rust-anything.json) stores this tail as `[..]`.
const FANOUT: &str = "url=https://x.dev/ attempts=1 error=fetch failed";

/// The exhausted lines of every recorded case with the environment that case ran with (its `env.add` entries).
fn recorded_cases() -> Vec<(HashMap<String, String>, Vec<String>)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../app-cases");
    let mut cases = Vec::new();
    for entry in std::fs::read_dir(&dir).expect("app-cases").flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|e| e != "stderr") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("stderr");
        let lines: Vec<String> = text
            .lines()
            .filter(|l| l.starts_with("[warn] tryFetch.exhausted "))
            .map(str::to_string)
            .collect();
        if lines.is_empty() {
            continue;
        }
        let toml = std::fs::read_to_string(path.with_extension("toml")).expect("case toml");
        let env = toml
            .lines()
            .filter_map(|l| l.strip_prefix("env.add."))
            .filter_map(|l| l.split_once(" = "))
            .map(|(k, v)| (k.to_string(), v.trim_matches('"').to_string()))
            .collect();
        cases.push((env, lines));
    }
    cases
}

fn exhausted(url: &str, attempts: u64, error: &str) -> LogEntry {
    LogEntry::warn("tryFetch.exhausted")
        .field("url", url)
        .field("attempts", attempts)
        .field("error", error)
}

#[test]
fn every_recorded_exhausted_line_is_what_this_crate_logs_under_the_cases_env() {
    let cases = recorded_cases();
    let total: usize = cases.iter().map(|(_, lines)| lines.len()).sum();
    assert!(total >= 30, "{total} recorded lines");
    for (env, lines) in &cases {
        let cfg = GtConfig::from_lookup(&|name| env.get(name).cloned()).expect("case env");
        let settings = LogSettings {
            level: cfg.log_level,
            format: cfg.log_format,
        };
        for line in lines {
            if line.ends_with("[..]") {
                let rendered = render(
                    &exhausted("https://x.dev/", 1, "fetch failed"),
                    settings,
                    "",
                )
                .expect("a warn line");
                assert_eq!(rendered.replace(FANOUT, "[..]"), *line, "env {env:?}");
                continue;
            }
            let rest = line.strip_prefix(PREFIX).expect("prefix");
            let (url, rest) = rest.split_once(" attempts=").expect("attempts");
            let (attempts, error) = rest.split_once(" error=").expect("error");
            let entry = exhausted(url, attempts.parse().expect("number"), error);
            assert_eq!(
                render(&entry, settings, "").as_deref(),
                Some(line.as_str()),
                "env {env:?}"
            );
        }
    }
}

#[test]
fn the_apps_default_error_level_hides_warnings_as_the_original_does() {
    let quiet =
        GtConfig::from_lookup(&|name| (name == "GT_LOG_LEVEL").then(|| "error".to_string()))
            .expect("env");
    let settings = LogSettings {
        level: quiet.log_level,
        format: quiet.log_format,
    };
    assert_eq!(
        render(
            &exhausted("https://x.dev/", 1, "fetch failed"),
            settings,
            ""
        ),
        None
    );
}

#[tokio::test]
async fn a_refused_connection_logs_the_exception_and_the_exhausted_line() {
    gt_net::testing::allow_loopback();
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .map(|a| a.port())
        .expect("a free port");
    let url = format!("http://127.0.0.1:{port}/offline-closed-port");
    assert_eq!(try_fetch(&url, 0, &[]).await, None);
    assert_eq!(
        captured_lines(&url),
        [
            format!("[debug] tryFetch.exception url={url} error=fetch failed attempt=0"),
            format!("[warn] tryFetch.exhausted url={url} attempts=1 error=fetch failed"),
        ]
    );
}

#[tokio::test]
async fn a_name_that_does_not_resolve_logs_the_recorded_line() {
    let url = "https://gt-net-offline.invalid/reference/react/";
    assert_eq!(try_fetch(url, 1, &[]).await, None);
    let lines = captured_lines(url);
    let want = format!("{PREFIX}{url} attempts=2 error=fetch failed");
    assert_eq!(lines.last(), Some(&want));
    assert_eq!(
        lines.len(),
        3,
        "two exceptions, then the exhausted line: {lines:?}"
    );
    assert_eq!(
        lines[0],
        format!("[debug] tryFetch.exception url={url} error=fetch failed attempt=0")
    );
    assert_eq!(
        lines[1],
        format!("[debug] tryFetch.exception url={url} error=fetch failed attempt=1")
    );
}

/// Needs a sandbox without network (`bwrap --dev-bind / / --unshare-net cargo test --test offline_logs -- --ignored`):
/// with network up this would fetch the real page. The recorded app cases ran offline like this.
#[tokio::test]
#[ignore = "run inside a network-less sandbox"]
async fn a_real_hostname_without_network_fails_fast_with_the_recorded_line() {
    let url = "https://react.dev/learn/";
    let started = std::time::Instant::now();
    assert_eq!(try_fetch(url, 0, &[]).await, None);
    assert!(
        started.elapsed() < std::time::Duration::from_secs(5),
        "{:?}",
        started.elapsed()
    );
    assert_eq!(
        captured_lines(url).last(),
        Some(&format!("{PREFIX}{url} attempts=1 error=fetch failed"))
    );
}
