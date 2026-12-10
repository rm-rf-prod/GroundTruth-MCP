//! Logic of `src/utils/evidence/` (ADR-014). The evidence-rs napi bindings re-export `port`; the app links it directly.

pub mod js;
pub mod port;
