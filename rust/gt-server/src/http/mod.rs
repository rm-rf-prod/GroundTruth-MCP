//! Streamable HTTP transport: `/mcp`, `/health` and `/metrics` (port of `http.ts` and `mcp-endpoint.ts`).

mod classify;
mod health;
mod legacy;
mod media;
mod modern;
mod sessions;
mod stream;

pub mod guards;
pub mod headers;
pub mod mcp;
pub mod request;
pub mod response;
pub mod server;
pub mod start;

pub use start::run;
