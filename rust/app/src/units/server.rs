//! Glue from the front door to the Rust server: gt-server runs every command (stdio MCP server, HTTP
//! server, one-shot CLI) over the tool crates through gt-host, so no command goes back to the original.

use std::process::ExitCode;
use std::sync::Arc;

use clap::ArgMatches;

pub fn run(_command: &str, _matches: &ArgMatches) -> ExitCode {
    // gt-server parses argv itself, the same way the original does; clap only picked the unit.
    let args = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(e) => {
            eprintln!("gt-mcp: {e}");
            return ExitCode::FAILURE;
        }
    };
    let code = runtime.block_on(gt_server::entry::run(Arc::new(gt_host::GtHost), args));
    ExitCode::from(u8::try_from(code).unwrap_or(1))
}
