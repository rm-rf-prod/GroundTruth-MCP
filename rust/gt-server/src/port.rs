//! The exported functions of `src/cli/` and `src/server/` in the shape the unit shells wrap.

use crate::cli::commands::{Route, route as route_args};
use crate::host::Host;

/// `flagName` (`src/cli/args.ts`).
pub fn flag_name(key: String) -> Result<String, String> {
    Ok(crate::cli::args::flag_name(&key))
}

/// `route` (`src/cli/commands.ts`): `"cli"` or `"server"`.
pub fn route(args: Vec<String>, stdin_is_tty: bool) -> Result<String, String> {
    Ok(match route_args(&args, stdin_is_tty) {
        Route::Cli => "cli",
        Route::Server => "server",
    }
    .to_string())
}

/// `helpText` (`src/server/cli.ts`).
pub fn help_text() -> Result<String, String> {
    Ok(crate::server_cli::help_text())
}

/// `handleCliFlags` (`src/server/cli.ts`): what a matched flag prints goes to `stdout`; the original then exits 0.
pub fn handle_cli_flags(host: &dyn Host, args: &[String], stdout: &mut String) -> Result<(), String> {
    stdout.extend(crate::server_cli::handle_cli_flags(host, args));
    Ok(())
}

#[cfg(test)]
mod tests;
