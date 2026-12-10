//! The tool, resource and prompt handlers of one server instance.

use gt_net::call_signal::CallSignal;
use serde_json::{Value, json};

use super::{Body, DOC_COST, Prepared, Reply, Server, TOOL_COST, fail, from_result, now};
use crate::jsonrpc::INVALID_PARAMS;
use crate::{golden, params, prompts, register_tools, resources};

impl Server {
    pub(super) fn call_tool(&self, params: Option<&Value>, signal: CallSignal) -> Prepared {
        if let Some(e) = params::check("tools/call", params) {
            return now(8, Reply::Err(e));
        }
        let name = params.and_then(|p| p["name"].as_str()).unwrap_or_default().to_string();
        let tool = golden::tool(&name).filter(|_| !prompts::PROTOTYPE_NAMES.contains(&name.as_str()));
        let Some(tool) = tool else {
            let why = if prompts::PROTOTYPE_NAMES.contains(&name.as_str()) { "disabled" } else { "not found" };
            return fail(5, INVALID_PARAMS, format!("Tool {name} {why}"));
        };
        let args = params.and_then(|p| p.get("arguments")).cloned().unwrap_or_else(|| json!({}));
        match crate::zod::parse_args(&tool["inputSchema"], &args) {
            Err(text) => now(
                8,
                Reply::Ok(json!({
                    "content": [{"type": "text", "text": format!("Input validation error: Invalid arguments for tool {name}: {text}")}],
                    "isError": true,
                })),
            ),
            Ok(parsed) => {
                let host = self.host.clone();
                let deadline = register_tools::default_deadline_ms(&name);
                let fut = async move { Reply::Ok(register_tools::guard_tool_call(host.as_ref(), &name, parsed, &signal, deadline).await) };
                Prepared { cost: TOOL_COST, body: Body::Later(Box::pin(fut)) }
            }
        }
    }

    pub(super) fn read_resource(&self, params: Option<&Value>) -> Prepared {
        if let Some(e) = params::check("resources/read", params) {
            return now(5, Reply::Err(e));
        }
        let uri = params.and_then(|p| p["uri"].as_str()).unwrap_or_default();
        match resources::resolve(uri) {
            Err(e) => now(5, Reply::Err(e)),
            Ok(resources::Read::Done(v)) => now(6, Reply::Ok(v)),
            Ok(resources::Read::Doc { href, library_id }) => {
                let host = self.host.clone();
                let fut = async move { Reply::Ok(resources::read_doc(host.as_ref(), &href, &library_id).await) };
                Prepared { cost: DOC_COST, body: Body::Later(Box::pin(fut)) }
            }
        }
    }

    pub(super) fn get_prompt(&self, params: Option<&Value>) -> Prepared {
        if let Some(e) = params::check("prompts/get", params) {
            return now(8, Reply::Err(e));
        }
        let name = params.and_then(|p| p["name"].as_str()).unwrap_or_default();
        let args = params.and_then(|p| p.get("arguments"));
        let found = prompts::get(name, args);
        let unknown = golden::prompts().iter().all(|p| p["name"] != name) && !prompts::PROTOTYPE_NAMES.contains(&name);
        let cost = if unknown {
            5
        } else if found.is_err() || args.is_some() {
            8
        } else {
            7
        };
        from_result(cost, found)
    }
}
