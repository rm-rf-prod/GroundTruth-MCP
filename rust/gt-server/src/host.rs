//! What gt-server needs from the layers above gt-net: the 14 tools, the docs resource and two lookups the
//! entry point prints. gt-host implements it with gt-tools; the dev binary stubs it.

use std::future::Future;
use std::pin::Pin;

use gt_net::call_signal::CallSignal;
use serde_json::Value;

pub type BoxFut<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// What a tool call carries besides its arguments: the signal of the client's cancellation or the deadline.
#[derive(Clone)]
pub struct ToolContext {
    pub signal: CallSignal,
}

/// A `gt://docs/{+libraryId}` read.
pub struct DocRead {
    pub mime_type: &'static str,
    pub text: String,
}

pub trait Host: Send + Sync + 'static {
    /// Runs one registered tool on arguments the schema already accepted (defaults applied, unknown keys
    /// dropped) and returns its CallToolResult object (`content`, optional `isError`, `structuredContent`).
    /// A tool that throws in the original comes back as an `isError` result with the exception message.
    fn call_tool<'a>(&'a self, name: &'a str, args: Value, ctx: ToolContext) -> BoxFut<'a, Value>;

    /// The body of a docs resource for a registry id or alias: unknown library, fetch failure and success
    /// are all a result (`Library not found: <id>`, `Failed to fetch docs for <name>`), never an error.
    fn read_doc<'a>(&'a self, library_id: &'a str) -> BoxFut<'a, DocRead>;

    /// The installation fingerprint shown in logs and `--health` (utils/watermark.ts getInstallId).
    fn install_id(&self) -> String;

    /// The trigger-phrase routing table printed by `--routing-table` (services/intent-router.ts).
    fn routing_table(&self) -> String;

    /// Validates the environment before anything runs (config.ts loads at import in the original); the message of
    /// an invalid setting is the error. `cli` is true for a one-shot command, whose log level defaults to warn.
    fn configure(&self, cli: bool) -> Result<(), String> {
        let _ = cli;
        gt_net::config::init_config().map(|_| ())?;
        gt_net::constants::init_disk_cache_dir().map(|_| ())
    }
}
