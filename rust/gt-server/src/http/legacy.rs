//! The 2025-era Streamable HTTP transport (SDK `WebStandardStreamableHTTPServerTransport`): one instance per
//! stateless request, or one per session.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde_json::Value;
use tokio::sync::{mpsc, watch};

use super::media::is_json_content_type;
use super::request::McpRequest;
use super::response::{KEEPALIVE, McpReply};
use super::stream::{Flights, respond};
use crate::core::Server;
use crate::host::Host;
use crate::message::{Msg, Parsed, classify};

mod checks;

const MAX_BATCH: usize = 100;
const KEEPALIVE_EVERY: Duration = Duration::from_secs(15);

#[derive(Default)]
struct State {
    session: Option<String>,
    initialized: bool,
    closed: bool,
    standalone: bool,
}

pub struct Legacy {
    server: Arc<Server>,
    flights: Flights,
    stateful: bool,
    state: Arc<Mutex<State>>,
    closed: watch::Sender<bool>,
}

fn fail(status: u16, code: i64, message: &str) -> McpReply {
    McpReply::plain_error(status, code, message)
}

impl Legacy {
    pub fn new(host: Arc<dyn Host>, stateful: bool) -> Arc<Self> {
        let (closed, _) = watch::channel(false);
        Arc::new(Legacy { server: Arc::new(Server::new(host)), flights: Flights::default(), stateful, state: Arc::default(), closed })
    }

    fn st(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn session_id(&self) -> Option<String> {
        self.st().session.clone()
    }

    pub fn is_closed(&self) -> bool {
        self.st().closed
    }

    pub fn close(&self) {
        self.st().closed = true;
        let _ = self.closed.send(true);
    }

    pub fn handle(&self, req: &McpRequest, parsed: Option<Value>) -> McpReply {
        if self.is_closed() {
            return fail(404, -32001, "Session not found");
        }
        match req.method.as_str() {
            "POST" => self.post(req, parsed),
            "GET" => self.get(req),
            "DELETE" => self.delete(req),
            _ => {
                let mut reply = fail(405, -32000, "Method not allowed.");
                reply.headers.retain(|(k, _)| k != "Allow");
                reply.headers.push(("Allow".into(), "GET, POST, DELETE".into()));
                reply
            }
        }
    }

    fn post(&self, req: &McpRequest, parsed: Option<Value>) -> McpReply {
        let accept = req.headers.get("accept").unwrap_or_default();
        if !accept.contains("application/json") || !accept.contains("text/event-stream") {
            return fail(406, -32000, "Not Acceptable: Client must accept both application/json and text/event-stream");
        }
        if !is_json_content_type(req.headers.get("content-type").as_deref()) {
            return fail(415, -32000, "Unsupported Media Type: Content-Type must be application/json");
        }
        let raw = match parsed.map_or_else(|| Self::parse_body(req), Ok) {
            Ok(v) => v,
            Err(reply) => return reply,
        };
        let items = match raw {
            Value::Array(a) if a.len() > MAX_BATCH => {
                return fail(400, -32600, "Invalid Request: Batch must not exceed 100 messages");
            }
            Value::Array(a) => a,
            other => vec![other],
        };
        let Some(messages) =
            items.into_iter().map(|v| if let Parsed::Msg(m) = classify(v) { Some(m) } else { None }).collect::<Option<Vec<_>>>()
        else {
            return fail(400, -32700, "Parse error: Invalid JSON-RPC message");
        };
        if let Some(reply) = self.admit(req, &messages) {
            return reply;
        }
        if !messages.iter().any(|m| matches!(m, Msg::Request { .. })) {
            for msg in &messages {
                if let Msg::Notification { method, params } = msg
                    && method == "notifications/cancelled"
                {
                    self.flights.cancel(params.as_ref());
                }
            }
            return McpReply::empty(202);
        }
        respond(self.server.clone(), self.flights.clone(), messages, self.session_id().as_deref())
    }

    fn get(&self, req: &McpRequest) -> McpReply {
        if !req.headers.get("accept").is_some_and(|a| a.contains("text/event-stream")) {
            return fail(406, -32000, "Not Acceptable: Client must accept text/event-stream");
        }
        if let Some(reply) = self.validate_session(req).or_else(|| self.validate_protocol(req)) {
            return reply;
        }
        let session = {
            let mut state = self.st();
            if state.standalone {
                return fail(409, -32000, "Conflict: Only one SSE stream is allowed per session");
            }
            state.standalone = true;
            state.session.clone()
        };
        let (tx, rx) = mpsc::channel(8);
        let (state, mut closed) = (self.state.clone(), self.closed.subscribe());
        tokio::spawn(async move {
            let mut tick = tokio::time::interval_at(tokio::time::Instant::now() + KEEPALIVE_EVERY, KEEPALIVE_EVERY);
            loop {
                tokio::select! {
                    _ = tick.tick() => if tx.send(KEEPALIVE.to_vec()).await.is_err() { break },
                    _ = closed.changed() => break,
                }
            }
            state.lock().unwrap_or_else(PoisonError::into_inner).standalone = false;
        });
        McpReply::sse(rx, session.as_deref())
    }

    fn delete(&self, req: &McpRequest) -> McpReply {
        if let Some(reply) = self.validate_session(req).or_else(|| self.validate_protocol(req)) {
            return reply;
        }
        self.close();
        McpReply::empty(200)
    }
}
