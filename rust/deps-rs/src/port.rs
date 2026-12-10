//! The Rust port of `src/utils/deps/`. The code lives in `gt-deps` (ADR-014) so that plain
//! crates and the app can link it without a second copy of these bindings.

#![forbid(unsafe_code)]

pub use gt_deps::port::*;
