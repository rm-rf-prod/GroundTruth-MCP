//! Port of `src/server/cli.ts`: the one-shot flags (`--version`, `--health`, `--routing-table`, `--help`).
//! The help text lives in gt-meta, which the server unit builds on.

use gt_net::constants::{SERVER_NAME, SERVER_VERSION, TOOL_COUNT};
use gt_net::json_out::stringify;
use serde_json::json;

use crate::host::Host;

pub use gt_meta::help_text;

/// The text a one-shot flag prints before the process exits 0, or None when no flag matched.
pub fn handle_cli_flags(host: &dyn Host, args: &[String]) -> Option<String> {
    let has = |a: &str, b: &str| args.iter().any(|x| x == a || x == b);
    if has("--version", "-v") {
        return Some(format!("{SERVER_NAME} v{SERVER_VERSION}\n"));
    }
    if args.iter().any(|x| x == "--health") {
        let health = json!({
            "status": "ok",
            "name": SERVER_NAME,
            "version": SERVER_VERSION,
            "installId": host.install_id(),
            "tools": TOOL_COUNT,
            "registryEntries": gt_registry::entries().len(),
            "node": NATIVE_RUNTIME,
        });
        return Some(format!("{}\n", stringify(&health)));
    }
    if args.iter().any(|x| x == "--routing-table") {
        return Some(format!("{}\n", host.routing_table()));
    }
    if has("--help", "-h") {
        return Some(help_text());
    }
    None
}

/// `process.version` in the original; a native binary has no Node runtime.
pub const NATIVE_RUNTIME: &str = "native";
