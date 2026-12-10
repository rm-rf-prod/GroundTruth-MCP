//! Port of `src/cli/session.ts`: the real request handlers driven in-process with the same JSON-RPC calls,
//! so input validation and isError wrapping are exactly what MCP clients get.

use std::sync::Arc;
use std::time::Duration;

use gt_net::call_signal::CallSignal;
use gt_net::constants::{SERVER_VERSION, tool_timeout_ms};
use serde_json::{Value, json};

use crate::core::{Body, Era, Reply, Server};
use crate::host::Host;
use crate::jsonrpc::RpcError;

/// The SDK's LATEST_PROTOCOL_VERSION; the legacy handshake answers with the newest 2025 revision either way.
const LATEST_PROTOCOL_VERSION: &str = "2026-07-28";

pub struct Session {
    server: Server,
    pub tools: Vec<Value>,
}

async fn settle(body: Body) -> Reply {
    match body {
        Body::Now(reply) => reply,
        Body::Later(fut) => fut.await,
    }
}

/// Outlives the server-side tool budget so its own timeout result wins.
async fn request(server: &Server, method: &str, params: Value) -> Result<Value, RpcError> {
    let prepared = server.prepare(Era::Legacy, method, Some(&params), CallSignal::new());
    let limit = Duration::from_millis((tool_timeout_ms() + 5000.0) as u64);
    match tokio::time::timeout(limit, settle(prepared.body)).await {
        Ok(Reply::Ok(value)) => Ok(value),
        Ok(Reply::Err(error)) => Err(error),
        Err(_) => Err(RpcError::new(-32001, format!("{method} timed out"))),
    }
}

impl Session {
    pub async fn open(host: Arc<dyn Host>) -> Result<Session, RpcError> {
        let server = Server::new(host);
        let hello = json!({"protocolVersion": LATEST_PROTOCOL_VERSION, "capabilities": {}, "clientInfo": {"name": "gt-mcp-cli", "version": SERVER_VERSION}});
        request(&server, "initialize", hello).await?;
        let listed = request(&server, "tools/list", json!({})).await?;
        let tools = listed["tools"].as_array().cloned().unwrap_or_default();
        Ok(Session { server, tools })
    }

    pub async fn call(&self, name: &str, args: Value) -> Result<Value, RpcError> {
        request(&self.server, "tools/call", json!({"name": name, "arguments": args})).await
    }
}
