//! The two Host answers the one-shot flags need; tools and docs are never asked for here.

use gt_server::host::{BoxFut, DocRead, Host, ToolContext};
use serde_json::{Value, json};

pub struct FlagHost;

impl Host for FlagHost {
    fn call_tool<'a>(
        &'a self,
        name: &'a str,
        _args: Value,
        _ctx: ToolContext,
    ) -> BoxFut<'a, Value> {
        Box::pin(async move {
            json!({"content": [{"type": "text", "text": format!("no tools behind {name}")}], "isError": true})
        })
    }

    fn read_doc<'a>(&'a self, library_id: &'a str) -> BoxFut<'a, DocRead> {
        Box::pin(async move {
            DocRead {
                mime_type: "text/plain",
                text: format!("Library not found: {library_id}"),
            }
        })
    }

    fn install_id(&self) -> String {
        gt_utils::port::get_install_id().unwrap_or_default()
    }

    fn routing_table(&self) -> String {
        gt_intent::port::render_routing_table().unwrap_or_default()
    }
}
