//! The whole program over a stub Host, for the replay tests: tools answer with a marker, docs are never found.

use std::sync::Arc;

use gt_server::host::{BoxFut, DocRead, Host, ToolContext};
use serde_json::{Value, json};

struct StubHost;

impl Host for StubHost {
    fn call_tool<'a>(&'a self, name: &'a str, _args: Value, _ctx: ToolContext) -> BoxFut<'a, Value> {
        Box::pin(async move { json!({"content": [{"type": "text", "text": format!("GT_STUB_TOOL_CALL {name}")}]}) })
    }

    fn read_doc<'a>(&'a self, library_id: &'a str) -> BoxFut<'a, DocRead> {
        Box::pin(async move { DocRead { mime_type: "text/plain", text: format!("Library not found: {library_id}") } })
    }

    fn install_id(&self) -> String {
        gt_utils::port::get_install_id().unwrap_or_default()
    }

    fn routing_table(&self) -> String {
        gt_intent::port::render_routing_table().unwrap_or_default()
    }
}

#[tokio::main]
async fn main() {
    let args = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    let code = gt_server::entry::run(Arc::new(StubHost), args).await;
    std::process::exit(code);
}
