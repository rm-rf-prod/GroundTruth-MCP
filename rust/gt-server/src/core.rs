//! The MCP request handlers of one server instance (port of `factory.ts` plus the SDK dispatch it relies on).
//! `prepare` decides a reply and a cost: how many pump ticks the original needs before it writes the reply.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use gt_net::call_signal::CallSignal;
use serde_json::{Value, json};

use crate::envelope;
use crate::golden;
use crate::host::{BoxFut, Host};
use crate::jsonrpc::{INVALID_PARAMS, METHOD_NOT_FOUND, RpcError};
use crate::params;

mod handlers;
mod stamp;

use stamp::stamp;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Era {
    Legacy,
    Modern,
}

pub enum Reply {
    Ok(Value),
    Err(RpcError),
}

pub enum Body {
    Now(Reply),
    Later(BoxFut<'static, Reply>),
}

pub struct Prepared {
    pub cost: u32,
    pub body: Body,
}

pub const LEGACY_VERSIONS: [&str; 5] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05", "2024-10-07"];
/// Pump ticks of a docs read and of a tool call that the Host answers without waiting (fitted on the order
/// transcripts; no transcript runs a valid tool call, so the tool figure is a guess).
pub const DOC_COST: u32 = 6;
pub const TOOL_COST: u32 = 9;

pub struct Server {
    host: Arc<dyn Host>,
    initialized: AtomicBool,
}

fn now(cost: u32, r: Reply) -> Prepared {
    Prepared { cost, body: Body::Now(r) }
}

fn fail(cost: u32, code: i64, message: String) -> Prepared {
    now(cost, Reply::Err(RpcError::new(code, message)))
}

fn from_result(cost: u32, r: Result<Value, RpcError>) -> Prepared {
    now(
        cost,
        match r {
            Ok(v) => Reply::Ok(v),
            Err(e) => Reply::Err(e),
        },
    )
}

fn list(method: &str) -> Option<Value> {
    golden::surface().get(method).cloned()
}

impl Server {
    pub fn new(host: Arc<dyn Host>) -> Self {
        Server { host, initialized: AtomicBool::new(false) }
    }

    pub fn host(&self) -> &Arc<dyn Host> {
        &self.host
    }

    fn initialize(&self, params: Option<&Value>) -> Prepared {
        if let Some(e) = params::check("initialize", params) {
            return now(0, Reply::Err(e));
        }
        let asked = params.and_then(|p| p["protocolVersion"].as_str()).unwrap_or_default();
        let version = if LEGACY_VERSIONS.contains(&asked) { asked } else { LEGACY_VERSIONS[0] };
        let mut result = golden::surface()["initialize"].clone();
        result["protocolVersion"] = json!(version);
        self.initialized.store(true, Ordering::SeqCst);
        now(4, Reply::Ok(result))
    }

    fn discover(&self) -> Prepared {
        let init = &golden::surface()["initialize"];
        let result = json!({"supportedVersions": [envelope::MODERN_REVISION], "capabilities": init["capabilities"], "instructions": init["instructions"]});
        now(4, Reply::Ok(result))
    }

    fn dispatch(&self, era: Era, method: &str, params: Option<&Value>, signal: CallSignal) -> Prepared {
        let plain = |key: &str| match params::check(key, params) {
            Some(e) => now(4, Reply::Err(e)),
            None => now(4, Reply::Ok(list(key).unwrap_or_else(|| json!({})))),
        };
        match (era, method) {
            (Era::Legacy, "initialize") => self.initialize(params),
            (Era::Legacy, "ping") => now(4, Reply::Ok(json!({}))),
            (Era::Modern, "server/discover") => self.discover(),
            (_, "tools/list" | "prompts/list" | "resources/list" | "resources/templates/list") => plain(method),
            (_, "tools/call") => self.call_tool(params, signal),
            (_, "prompts/get") => self.get_prompt(params),
            (_, "resources/read") => self.read_resource(params),
            _ => fail(0, METHOD_NOT_FOUND, "Method not found".into()),
        }
    }

    pub fn prepare(&self, era: Era, method: &str, params: Option<&Value>, signal: CallSignal) -> Prepared {
        let known = era == Era::Legacy
            || matches!(
                method,
                "server/discover"
                    | "tools/list"
                    | "tools/call"
                    | "prompts/list"
                    | "prompts/get"
                    | "resources/list"
                    | "resources/templates/list"
                    | "resources/read"
            );
        if era == Era::Modern
            && known
            && let Some(message) = envelope::check_inbound(params)
        {
            return fail(0, INVALID_PARAMS, message);
        }
        let prepared = self.dispatch(era, method, params, signal);
        if era == Era::Legacy {
            return prepared;
        }
        let method = method.to_string();
        let body = match prepared.body {
            Body::Now(r) => Body::Now(stamp(&method, r)),
            Body::Later(f) => Body::Later(Box::pin(async move { stamp(&method, f.await) })),
        };
        Prepared { cost: prepared.cost, body }
    }
}
