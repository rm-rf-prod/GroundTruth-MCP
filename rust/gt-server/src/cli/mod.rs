//! One-shot CLI: `gt-mcp <command>` runs a tool in-process and prints its result (port of `src/cli/`).

pub mod args;
pub use gt_meta::commands;
pub mod flush;
pub mod pretty;
pub mod render;
pub mod run;
pub mod session;
pub mod text;
