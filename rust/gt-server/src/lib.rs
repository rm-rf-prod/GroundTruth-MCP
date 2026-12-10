//! MCP layer, one-shot CLI and entry point of the GroundTruth Rust port.

#![forbid(unsafe_code)]

pub mod cli;
pub mod core;
pub mod engine;
pub mod entry;
pub mod envelope;
pub mod golden;
pub mod host;
pub mod http;
pub mod instructions;
pub mod jsonrpc;
pub mod message;
pub mod params;
pub mod parse_args;
pub mod port;
pub mod prompts;
pub mod register_tools;
pub mod resources;
pub mod server_cli;
pub mod stdio;
pub mod v8json;
pub mod version_check;
pub mod zod;
