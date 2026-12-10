//! Replays tests/data/http-battery.json over raw TCP: the same request must get the same status, headers and body
//! as the original gave in each of its HTTP configurations.

mod common;

use std::sync::Arc;
use std::time::Duration;

use gt_net::constants::SERVER_VERSION;
use gt_server::http::server::{App, Options, serve};
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// The version the original reported when the battery was recorded.
const RECORDED_VERSION: &str = "8.1.1";

/// Headers the recorder drops: the wire framing and the clock.
const DROP: [&str; 5] = ["date", "connection", "keep-alive", "content-length", "transfer-encoding"];

struct Res {
    status: u16,
    headers: Vec<(String, String)>,
    body: String,
    partial: bool,
}

fn options(name: &str) -> (Options, bool) {
    let (hosts, token, stateful) = match name {
        "stateful" => (Some(vec![]), None, true),
        "token" => (Some(vec![]), Some("secret".to_string()), false),
        "public" => (None, Some("secret".to_string()), false),
        "allowed" => (Some(vec!["example.test".to_string(), "other.test:99".to_string()]), None, false),
        _ => (Some(vec![]), None, false),
    };
    (Options { allowed_hosts: hosts, token }, stateful)
}

fn raw_request(req: &Value, sids: &[(&str, String)]) -> Vec<u8> {
    let fill = |v: &str| sids.iter().fold(v.to_string(), |acc, (k, new)| acc.replace(&format!("{{{k}}}"), new));
    let given = req["headers"].as_object().cloned().unwrap_or_default();
    let mut lines = vec![format!("{} {} HTTP/1.1", req["method"].as_str().unwrap_or("GET"), req["path"].as_str().unwrap_or("/"))];
    match given.get("host") {
        Some(Value::Null) => {}
        Some(v) => lines.push(format!("host: {}", v.as_str().unwrap_or_default())),
        None => lines.push("host: 127.0.0.1".into()),
    }
    lines.push("connection: close".into());
    for (k, v) in given.iter().filter(|(k, _)| *k != "host") {
        lines.push(format!("{k}: {}", fill(v.as_str().unwrap_or_default())));
    }
    let body = req["body"].as_str();
    if body.is_some() && !given.contains_key("content-length") {
        lines.push(format!("content-length: {}", body.map_or(0, str::len)));
    }
    let mut out = (lines.join("\r\n") + "\r\n\r\n").into_bytes();
    out.extend_from_slice(body.unwrap_or_default().as_bytes());
    out
}

async fn exchange(addr: std::net::SocketAddr, raw: Vec<u8>, wait: Duration) -> (Vec<u8>, bool) {
    let Ok(mut socket) = TcpStream::connect(addr).await else {
        return (Vec::new(), false);
    };
    let _ = socket.write_all(&raw).await;
    let (mut data, mut buf) = (Vec::new(), vec![0u8; 65_536]);
    let deadline = tokio::time::Instant::now() + wait;
    loop {
        match tokio::time::timeout_at(deadline, socket.read(&mut buf)).await {
            Err(_) => return (data, true),
            Ok(Ok(0) | Err(_)) => return (data, false),
            Ok(Ok(n)) => data.extend_from_slice(&buf[..n]),
        }
    }
}

fn dechunk(mut rest: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    while let Some(eol) = rest.windows(2).position(|w| w == b"\r\n") {
        let size = usize::from_str_radix(String::from_utf8_lossy(&rest[..eol]).trim(), 16).unwrap_or(0);
        if size == 0 || rest.len() < eol + 2 + size {
            break;
        }
        out.extend_from_slice(&rest[eol + 2..eol + 2 + size]);
        rest = rest.get(eol + 2 + size + 2..).unwrap_or_default();
    }
    out
}

fn parse(data: &[u8], partial: bool) -> Res {
    let text = String::from_utf8_lossy(data).into_owned();
    let Some(split) = text.find("\r\n\r\n") else {
        return Res { status: 0, headers: vec![], body: String::new(), partial };
    };
    let mut lines = text[..split].split("\r\n");
    let status = lines.next().and_then(|l| l.split(' ').nth(1)).and_then(|s| s.parse().ok()).unwrap_or(0);
    let headers: Vec<(String, String)> =
        lines.filter_map(|l| l.split_once(':').map(|(k, v)| (k.to_ascii_lowercase(), v.trim().to_string()))).collect();
    let rest = &data[split + 4..];
    let chunked = headers.iter().any(|(k, v)| k == "transfer-encoding" && v.contains("chunked"));
    let body = String::from_utf8_lossy(&if chunked { dechunk(rest) } else { rest.to_vec() }).into_owned();
    Res { status, headers: headers.into_iter().filter(|(k, _)| !DROP.contains(&k.as_str())).collect(), body, partial }
}

/// The uptime in /health and /metrics moves with the clock.
fn mask_uptime(body: &str) -> String {
    ["\"uptime\":", "\ngt_uptime_seconds "].iter().fold(body.to_string(), |text, key| {
        let Some(at) = text.find(key) else {
            return text;
        };
        let from = at + key.len();
        let len = text[from..].find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(text.len() - from);
        format!("{}0{}", &text[..from], &text[from + len..])
    })
}

fn diff(want: &Value, got: &Res) -> Option<String> {
    let r = &want["response"];
    let want_headers: Vec<(String, String)> = r["headers"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|h| (h[0].as_str().unwrap_or_default().to_string(), h[1].as_str().unwrap_or_default().to_string()))
        .collect();
    let got_headers: Vec<(String, String)> =
        got.headers.iter().map(|(k, v)| (k.clone(), if k == "mcp-session-id" { "<sid>".into() } else { v.clone() })).collect();
    let mut problems = Vec::new();
    if r["status"].as_u64() != Some(u64::from(got.status)) {
        problems.push(format!("status {} want {}", got.status, r["status"]));
    }
    if want_headers != got_headers {
        problems.push(format!("headers {got_headers:?} want {want_headers:?}"));
    }
    let want_body = mask_uptime(r["body"].as_str().unwrap_or_default());
    if want_body != mask_uptime(&got.body) {
        let got_body = mask_uptime(&got.body);
        let at = want_body.chars().zip(got_body.chars()).take_while(|(a, b)| a == b).count();
        let around = |s: &str| s.chars().skip(at.saturating_sub(40)).take(120).collect::<String>();
        problems.push(format!("body differs at {at}: {:?} want {:?}", around(&got_body), around(&want_body)));
    }
    if r["partial"].as_bool().unwrap_or(false) != got.partial {
        problems.push(format!("partial {} want {}", got.partial, r["partial"]));
    }
    (!problems.is_empty()).then(|| {
        format!("{}/{}: {}", want["cfg"].as_str().unwrap_or_default(), want["name"].as_str().unwrap_or_default(), problems.join("; "))
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn matches_the_original_over_http() {
    let dir = tempfile::tempdir().expect("temp dir");
    gt_net::constants::set_disk_cache_dir_for_tests(dir.path().to_str().expect("utf-8 path"));
    let cases: Vec<Value> =
        serde_json::from_str(&include_str!("data/http-battery.json").replace(RECORDED_VERSION, SERVER_VERSION)).expect("battery parses");
    assert_eq!(cases.len(), 293);
    let mut failures = Vec::new();
    let mut current = ("".to_string(), None::<(std::net::SocketAddr, Vec<(&str, String)>)>);
    for case in &cases {
        let cfg = case["cfg"].as_str().unwrap_or_default().to_string();
        if current.0 != cfg {
            let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
            let addr = listener.local_addr().expect("addr");
            let (opts, stateful) = options(&cfg);
            tokio::spawn(serve(listener, App::new(Arc::new(common::StubHost), opts, stateful), std::future::pending()));
            current = (cfg, Some((addr, vec![("sid", String::new()), ("sid2", String::new())])));
        }
        let Some((addr, sids)) = current.1.as_mut() else {
            continue;
        };
        let wait = Duration::from_millis(if case["name"].as_str().is_some_and(|n| n.contains("listen")) { 700 } else { 3000 });
        let (data, partial) = exchange(*addr, raw_request(&case["request"], sids), wait).await;
        let got = parse(&data, partial);
        if let (Some(slot), Some(sid)) = (case["capture"].as_str(), got.headers.iter().find(|(k, _)| k == "mcp-session-id"))
            && let Some(entry) = sids.iter_mut().find(|(k, _)| *k == slot)
        {
            entry.1 = sid.1.clone();
        }
        failures.extend(diff(case, &got));
    }
    assert!(
        failures.is_empty(),
        "{} of {} differ:\n{}",
        failures.len(),
        cases.len(),
        failures.iter().take(12).cloned().collect::<Vec<_>>().join("\n")
    );
}
