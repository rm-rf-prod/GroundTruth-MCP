//! The Rust port of `src/utils/evidence/`. The code lives in `gt-evidence` (ADR-014) so that plain
//! crates and the app can link it without a second copy of these bindings.

#![forbid(unsafe_code)]

pub use gt_evidence::port::*;

#[cfg(test)]
#[path = "port_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "render_tests.rs"]
mod render_tests;
