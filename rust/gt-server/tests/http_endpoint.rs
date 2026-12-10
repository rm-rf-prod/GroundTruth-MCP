//! The endpoint's behaviour that the recorded battery cannot show: keepalive, cancellation across requests,
//! idle sessions, the standalone stream and the startup refusals.

mod common;

use std::sync::Arc;
use std::time::Duration;

use gt_server::host::{BoxFut, DocRead, Host, ToolContext};
use gt_server::http::headers::Headers;
use gt_server::http::mcp::Endpoint;
use gt_server::http::request::{McpRequest, ReqBody};
use gt_server::http::response::{Body, McpReply};
use gt_server::http::start::run_with;
use serde_json::{Value, json};
use tokio::sync::{Notify, mpsc};

/// A tool call that runs until it is released or cancelled.
struct GateHost(Arc<Notify>);

impl Host for GateHost {
    fn call_tool<'a>(&'a self, _name: &'a str, _args: Value, ctx: ToolContext) -> BoxFut<'a, Value> {
        let gate = self.0.clone();
        Box::pin(async move {
            tokio::select! { () = gate.notified() => {}, _ = ctx.signal.aborted() => {} }
            json!({"content": [{"type": "text", "text": "done"}]})
        })
    }

    fn read_doc<'a>(&'a self, id: &'a str) -> BoxFut<'a, DocRead> {
        Box::pin(async move { DocRead { mime_type: "text/plain", text: id.to_string() } })
    }

    fn install_id(&self) -> String {
        "test".into()
    }

    fn routing_table(&self) -> String {
        String::new()
    }
}

/// A call that never ends by itself; it reports through the Notify when its abort signal fires.
struct ProbeHost(Arc<Notify>);

impl Host for ProbeHost {
    fn call_tool<'a>(&'a self, _name: &'a str, _args: Value, ctx: ToolContext) -> BoxFut<'a, Value> {
        let (probe, signal) = (self.0.clone(), ctx.signal.clone());
        // Spawned, so the report survives the server dropping the call's future.
        tokio::spawn(async move {
            signal.aborted().await;
            probe.notify_one();
        });
        Box::pin(std::future::pending())
    }

    fn read_doc<'a>(&'a self, id: &'a str) -> BoxFut<'a, DocRead> {
        Box::pin(async move { DocRead { mime_type: "text/plain", text: id.to_string() } })
    }

    fn install_id(&self) -> String {
        "test".into()
    }

    fn routing_table(&self) -> String {
        String::new()
    }
}

const INIT: &str = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#;
const CALL: &str = r#"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"gt_get_docs","arguments":{"libraryId":"react"}}}"#;
const CANCEL: &str = r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":7}}"#;
const KEEPALIVE: &[u8] = b": keepalive\n\n";

fn request(method: &str, headers: &[(&str, &str)], body: &str) -> McpRequest {
    let pairs = headers.iter().map(|(k, v)| (k.to_string(), v.to_string()));
    McpRequest { method: method.into(), headers: Headers::new(pairs), body: ReqBody::Bytes(body.as_bytes().to_vec()) }
}

fn post(body: &str, session: Option<&str>) -> McpRequest {
    let mut headers = vec![("content-type", "application/json"), ("accept", "application/json, text/event-stream")];
    headers.extend(session.map(|s| ("mcp-session-id", s)));
    request("POST", &headers, body)
}

fn session_of(reply: &McpReply) -> Option<String> {
    reply.headers.iter().find(|(k, _)| k == "mcp-session-id").map(|(_, v)| v.clone())
}

fn stream(reply: McpReply) -> mpsc::Receiver<Vec<u8>> {
    match reply.body {
        Body::Stream(rx) => rx,
        _ => panic!("expected an event stream, got status {}", reply.status),
    }
}

async fn open_session(endpoint: &Endpoint) -> String {
    let reply = endpoint.fetch(post(INIT, None)).await;
    let id = session_of(&reply).expect("session id");
    let mut rx = stream(reply);
    while rx.recv().await.is_some() {}
    id
}

#[tokio::test(start_paused = true)]
async fn keepalive_comment_while_a_call_runs() {
    let gate = Arc::new(Notify::new());
    let endpoint = Endpoint::new(Arc::new(GateHost(gate.clone())), false);
    let mut rx = stream(endpoint.fetch(post(CALL, None)).await);
    tokio::time::sleep(Duration::from_secs(16)).await;
    assert_eq!(rx.recv().await.as_deref(), Some(KEEPALIVE));
    gate.notify_one();
    let frame = String::from_utf8(rx.recv().await.expect("result frame")).expect("utf-8");
    assert!(frame.starts_with("event: message\ndata: {\"result\":{\"content\":"), "{frame}");
    assert!(rx.recv().await.is_none(), "the stream ends with the last reply");
}

#[tokio::test(start_paused = true)]
async fn a_client_that_leaves_aborts_its_running_calls() {
    let probe = Arc::new(Notify::new());
    let endpoint = Endpoint::new(Arc::new(ProbeHost(probe.clone())), false);
    drop(stream(endpoint.fetch(post(CALL, None)).await));
    tokio::time::timeout(Duration::from_secs(60), probe.notified()).await.expect("the call was aborted");
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_call_leaves_the_stream_open_without_a_reply() {
    let endpoint = Endpoint::new(Arc::new(GateHost(Arc::new(Notify::new()))), true);
    let session = open_session(&endpoint).await;
    let mut rx = stream(endpoint.fetch(post(CALL, Some(&session))).await);
    assert_eq!(endpoint.fetch(post(CANCEL, Some(&session))).await.status, 202);
    tokio::time::sleep(Duration::from_secs(16)).await;
    assert_eq!(rx.recv().await.as_deref(), Some(KEEPALIVE));
    assert!(matches!(rx.try_recv(), Err(mpsc::error::TryRecvError::Empty)));
}

#[tokio::test]
async fn idle_sessions_go_on_the_next_request() {
    let endpoint = Endpoint::with_idle(Arc::new(common::StubHost), true, Duration::from_millis(50));
    let session = open_session(&endpoint).await;
    assert_eq!(endpoint.session_count(), 1);
    tokio::time::sleep(Duration::from_millis(120)).await;
    let reply = endpoint.fetch(post(r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#, Some(&session))).await;
    assert_eq!(reply.status, 404);
    assert_eq!(endpoint.session_count(), 0);
}

#[tokio::test]
async fn one_standalone_stream_per_session_until_it_is_deleted() {
    let endpoint = Endpoint::new(Arc::new(common::StubHost), true);
    let session = open_session(&endpoint).await;
    let get = || request("GET", &[("accept", "text/event-stream"), ("mcp-session-id", &session)], "");
    let mut rx = stream(endpoint.fetch(get()).await);
    assert_eq!(endpoint.fetch(get()).await.status, 409);
    assert_eq!(endpoint.fetch(request("DELETE", &[("mcp-session-id", &session)], "")).await.status, 200);
    assert!(rx.recv().await.is_none(), "closing the session ends its stream");
    assert_eq!(endpoint.fetch(get()).await.status, 404);
    assert_eq!(endpoint.session_count(), 0);
}

#[tokio::test]
async fn startup_refusals_exit_with_one() {
    let env = |pairs: &'static [(&str, &str)]| move |name: &str| pairs.iter().find(|(k, _)| *k == name).map(|(_, v)| v.to_string());
    let host: Arc<dyn Host> = Arc::new(common::StubHost);
    for port in ["0", "65536", "abc", "", "-5"] {
        let none = env(&[]);
        assert_eq!(run_with(host.clone(), port, &none, std::future::ready(())).await, 1, "port {port:?}");
    }
    let public = env(&[("GT_HTTP_HOST", "0.0.0.0")]);
    assert_eq!(run_with(host.clone(), "8080", &public, std::future::ready(())).await, 1, "public bind needs a token");
    let taken = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = taken.local_addr().expect("addr").port().to_string();
    let loopback = env(&[]);
    assert_eq!(run_with(host, &port, &loopback, std::future::ready(())).await, 1, "port in use");
}
