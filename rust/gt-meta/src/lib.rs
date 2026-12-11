//! The server's identity and command-line surface: name, version, tool count, the command table and
//! the help text. It has no dependencies, so the server unit and every other crate can share it.

#![forbid(unsafe_code)]

pub mod commands;
mod help;

pub use help::help_text;

/// `SERVER_NAME` of `src/constants.ts`.
pub const SERVER_NAME: &str = "GroundTruth";
/// `SERVER_VERSION` of `src/constants.ts`; `npm version` writes the package.json version here.
pub const SERVER_VERSION: &str = "9.0.1";
/// The tools the server registers.
pub const TOOL_COUNT: u32 = 14;
