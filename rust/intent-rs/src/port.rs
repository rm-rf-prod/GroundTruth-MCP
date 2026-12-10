//! The Rust port of `src/services/intent/`. The code lives in `gt-intent` (ADR-014) so that plain
//! crates and the app can link it without a second copy of these bindings.

#![forbid(unsafe_code)]

pub use gt_intent::port::*;
