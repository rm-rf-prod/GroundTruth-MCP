//! Logic of `src/utils/` (ADR-014). The utils-rs napi bindings re-export `port`; the app links it directly.

pub mod evidence_gate;
pub mod js;
pub mod port;
