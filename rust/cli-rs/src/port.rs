//! The Rust port of `src/cli/`. The code lives in `gt-server` (ADR-014) so that plain crates and the app can
//! link it without a second copy of these bindings.

#![forbid(unsafe_code)]

pub use gt_server::port::{flag_name, route};
