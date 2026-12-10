//! A Host that answers like the original does for unknown libraries and echoes tool calls.

use gt_server::host::{BoxFut, DocRead, Host, ToolContext};
use serde_json::{Value, json};

pub struct StubHost;

impl Host for StubHost {
    fn call_tool<'a>(&'a self, name: &'a str, _args: Value, _ctx: ToolContext) -> BoxFut<'a, Value> {
        Box::pin(async move { json!({"content": [{"type": "text", "text": format!("stub {name}")}]}) })
    }

    fn read_doc<'a>(&'a self, library_id: &'a str) -> BoxFut<'a, DocRead> {
        Box::pin(async move { DocRead { mime_type: "text/plain", text: format!("Library not found: {library_id}") } })
    }

    fn install_id(&self) -> String {
        "958589e0".into()
    }

    fn routing_table(&self) -> String {
        String::new()
    }
}
