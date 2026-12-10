//! The Rust port of `src/server/`. The code lives in `gt-server` (ADR-014); this file adds the Host the
//! one-shot flags read from.

#![forbid(unsafe_code)]

mod port_host;

/// Port of `helpText` (`src/server/cli.ts`).
pub fn help_text() -> Result<String, String> {
    gt_server::port::help_text()
}

/// Port of `handleCliFlags` (`src/server/cli.ts:86`): the flag's output goes to `stdout`, the original then exits 0.
pub async fn handle_cli_flags(args: Vec<String>, stdout: &mut String) -> Result<(), String> {
    gt_server::port::handle_cli_flags(&port_host::FlagHost, &args, stdout)
}
