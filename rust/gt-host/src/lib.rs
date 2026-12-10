//! The Host gt-server runs on: each registered tool by name, the `gt://docs/{+libraryId}` resource
//! (src/server/resources.ts), the installation fingerprint and the routing table.

mod docs;

use gt_server::host::{BoxFut, DocRead, Host, ToolContext};
use serde_json::{Value, json};

pub struct GtHost;

async fn run_tool(name: &str, args: &Value) -> Value {
    match name {
        "gt_audit" => gt_tools_audit::audit::handle(args).await,
        "gt_auto_scan" => gt_tools_audit::auto_scan::handle(args).await,
        "gt_best_practices" => gt_tools_bp::best_practices::handle(args).await,
        "gt_get_docs" => gt_tools_docs::docs::handle(args).await,
        "gt_compare" => gt_tools_docs::compare::handle(args).await,
        "gt_batch_resolve" => gt_tools_docs::batch_resolve::handle(args).await,
        "gt_resolve_library" => gt_tools_search::resolve::handle(args).await,
        "gt_search" => gt_tools_search::search::handle(args).await,
        "gt_dispatch" => gt_tools_search::dispatch::handle(args).await,
        "gt_snippets" => gt_tools_search::snippets::handle(args).await,
        "gt_examples" => gt_tools_search::examples::handle(args).await,
        "gt_compat" => gt_tools_compat::compat::handle(args).await,
        "gt_migration" => gt_tools_compat::migration::handle(args).await,
        "gt_changelog" => gt_tools_compat::changelog::handle(args).await,
        // gt-server calls only the tools it registered, so this arm answers no real request.
        _ => {
            json!({"content": [{"type": "text", "text": format!("Tool {name} not found")}], "isError": true})
        }
    }
}

impl Host for GtHost {
    fn call_tool<'a>(&'a self, name: &'a str, args: Value, _ctx: ToolContext) -> BoxFut<'a, Value> {
        Box::pin(async move { run_tool(name, &args).await })
    }

    fn read_doc<'a>(&'a self, library_id: &'a str) -> BoxFut<'a, DocRead> {
        Box::pin(docs::read_doc(library_id))
    }

    fn install_id(&self) -> String {
        gt_utils::port::get_install_id().unwrap_or_default()
    }

    fn routing_table(&self) -> String {
        gt_intent::port::render_routing_table().unwrap_or_default()
    }
}
