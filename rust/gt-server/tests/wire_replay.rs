//! Replays the transcripts recorded from the original (tests/data/wire.json): same bytes in, same lines out.

mod common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use gt_net::config::{LogFormat, LogLevel};
use gt_net::constants::SERVER_VERSION;
use gt_net::logger::{LogEntry, LogSettings, render};
use gt_server::stdio::serve;
use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

/// The version the original reported when the transcripts were recorded.
const RECORDED_VERSION: &str = "8.1.1";
const SETTINGS: LogSettings = LogSettings { level: LogLevel::Info, format: LogFormat::Text };

fn shrink(line: &str) -> String {
    if line.chars().count() > 20_000 {
        let hex: String = Sha256::digest(line.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
        return format!("@sha256:{hex}:{}", line.len());
    }
    line.to_string()
}

async fn run(chunks: Vec<String>) -> (Vec<String>, Vec<String>) {
    let (mut tx, rx) = tokio::io::duplex(1 << 20);
    let (mut out_tx, mut out_rx) = tokio::io::duplex(1 << 26);
    let logs: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(vec![
        render(&LogEntry::info(&format!("GroundTruth v{SERVER_VERSION} running via stdio [958589e0]")), SETTINGS, "").unwrap_or_default(),
    ]));
    let sink = logs.clone();
    let log = move |e: LogEntry| {
        if let Some(l) = render(&e, SETTINGS, "") {
            sink.lock().expect("logs").push(l);
        }
    };
    let server = serve(Arc::new(common::StubHost), rx, &mut out_tx, &log, Duration::from_millis(300));
    let feed = async move {
        for c in chunks {
            let bytes = match c.strip_prefix("@x*") {
                Some(n) => vec![b'x'; n.parse().unwrap_or(0)],
                None => c.into_bytes(),
            };
            if tx.write_all(&bytes).await.is_err() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        let _ = tx.shutdown().await;
    };
    tokio::join!(server, feed);
    drop(out_tx);
    let mut text = String::new();
    tokio::io::AsyncReadExt::read_to_string(&mut out_rx, &mut text).await.expect("utf8");
    let lines = text.lines().filter(|l| !l.is_empty()).map(shrink).collect();
    (lines, logs.lock().expect("logs").clone())
}

fn describe(label: &str, want: &[String], got: &[String]) -> String {
    let at = want.iter().zip(got).position(|(w, g)| w != g).unwrap_or(want.len().min(got.len()));
    if want.len() == got.len() && at == want.len() {
        return format!("  {label}: same");
    }
    let (w, g) = (want.get(at).map_or("<none>", String::as_str), got.get(at).map_or("<none>", String::as_str));
    let col = w.chars().zip(g.chars()).position(|(a, b)| a != b).unwrap_or(0);
    let around = |s: &str| s.chars().skip(col.saturating_sub(60)).take(160).collect::<String>();
    format!(
        "  {label}: want {} lines got {} lines; line {at} differs at col {col}\n    want ..{}\n    got  ..{}",
        want.len(),
        got.len(),
        around(w),
        around(g)
    )
}

fn same_stderr(want: &[String], got: &[String]) -> bool {
    // The original dumps a zod union here (BREAKS: the text differs, the line and level do not).
    let key = |l: &str| {
        if l.starts_with("[error] MCP stdio transport error error=[") || l.ends_with("error=Error: invalid JSON-RPC message") {
            "[error] invalid message".to_string()
        } else {
            l.to_string()
        }
    };
    let squash = |l: &str| l.split_whitespace().collect::<Vec<_>>().join(" ");
    want.iter().map(|l| key(&squash(l))).collect::<Vec<_>>() == got.iter().map(|l| key(&squash(l))).collect::<Vec<_>>()
}

// Paused clock: the 25 ms gaps between chunks elapse only when every task is idle, so machine load cannot merge reads.
#[tokio::test(start_paused = true)]
async fn matches_the_recorded_transcripts() {
    let cases: Vec<Value> =
        serde_json::from_str(&include_str!("data/wire.json").replace(RECORDED_VERSION, SERVER_VERSION)).expect("wire.json");
    let mut tasks = Vec::new();
    let only = std::env::var("WIRE_ONLY").unwrap_or_default();
    for c in cases.into_iter().filter(|c| c["name"].as_str().is_some_and(|n| n.starts_with(&only))) {
        tasks.push(tokio::spawn(async move {
            let name = c["name"].as_str().unwrap_or_default().to_string();
            let chunks: Vec<String> = c["chunks"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect();
            let strs = |k: &str| c[k].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect::<Vec<_>>();
            let (want_out, want_err) = (strs("stdout"), strs("stderr"));
            let (out, err) = run(chunks).await;
            let ok = out == want_out && same_stderr(&want_err, &err);
            (name, ok, want_out, out, want_err, err)
        }));
    }
    let mut bad = Vec::new();
    for t in tasks {
        let (name, ok, wo, go, we, ge) = t.await.expect("task");
        if !ok {
            bad.push(format!("{name}\n{}\n{}", describe("out", &wo, &go), describe("err", &we, &ge)));
        }
    }
    let shown: Vec<_> = bad.iter().take(std::env::var("WIRE_SHOW").ok().and_then(|v| v.parse().ok()).unwrap_or(6)).cloned().collect();
    assert!(
        bad.is_empty(),
        "{} scenarios differ; first:\n{}\nnames: {:?}",
        bad.len(),
        shown.join("\n"),
        bad.iter().map(|b| b.lines().next().unwrap_or_default().to_string()).collect::<Vec<_>>()
    );
}
