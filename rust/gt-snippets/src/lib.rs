//! Logic of `src/utils/snippets/` (ADR-014). The snippets-rs napi bindings re-export `port`; the app links it directly.

pub mod js;
pub mod port;
