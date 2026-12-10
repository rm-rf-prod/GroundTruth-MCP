//! What the MCP endpoint answers: a status, headers and a whole or streamed body.

use gt_net::json_out::stringify;
use serde_json::{Map, Value, json};
use tokio::sync::mpsc;

pub enum Body {
    Empty,
    Full(Vec<u8>),
    /// Server-sent events: frames arrive as they are produced; the stream ends when the sender is dropped.
    Stream(mpsc::Receiver<Vec<u8>>),
}

pub struct McpReply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Body,
}

fn h(name: &str, value: &str) -> (String, String) {
    (name.to_string(), value.to_string())
}

impl McpReply {
    pub fn empty(status: u16) -> Self {
        McpReply { status, headers: Vec::new(), body: Body::Empty }
    }

    pub fn json_text(status: u16, text: String) -> Self {
        McpReply { status, headers: vec![h("Content-Type", "application/json")], body: Body::Full(text.into_bytes()) }
    }

    /// `jsonRpcErrorResponse`: the error envelope the entry builds itself (key order: jsonrpc, error, id).
    pub fn error(status: u16, code: i64, message: &str, data: Option<Value>, id: Value) -> Self {
        let mut error = Map::new();
        error.insert("code".into(), json!(code));
        error.insert("message".into(), json!(message));
        if let Some(data) = data {
            error.insert("data".into(), data);
        }
        let body = json!({"jsonrpc": "2.0", "error": Value::Object(error), "id": id});
        let mut reply = Self::json_text(status, stringify(&body));
        if status == 405 {
            reply.headers.push(h("Allow", "POST"));
        }
        reply
    }

    /// An error with a null id, the shape of most transport answers.
    pub fn plain_error(status: u16, code: i64, message: &str) -> Self {
        Self::error(status, code, message, None, Value::Null)
    }

    pub fn sse(rx: mpsc::Receiver<Vec<u8>>, session: Option<&str>) -> Self {
        let mut headers = vec![
            h("Content-Type", "text/event-stream"),
            h("Cache-Control", "no-cache, no-transform"),
            h("Connection", "keep-alive"),
            h("X-Accel-Buffering", "no"),
        ];
        if let Some(id) = session {
            headers.push(h("mcp-session-id", id));
        }
        McpReply { status: 200, headers, body: Body::Stream(rx) }
    }

    pub fn with_session(mut self, session: Option<&str>) -> Self {
        if let Some(id) = session {
            self.headers.push(h("mcp-session-id", id));
        }
        self
    }
}

/// One SSE message frame.
pub fn frame(message: &str) -> Vec<u8> {
    format!("event: message\ndata: {message}\n\n").into_bytes()
}

pub const KEEPALIVE: &[u8] = b": keepalive\n\n";
