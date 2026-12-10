//! The fixture tree as a crate: tests reach gt-cache, home and projects through this dev-dependency,
//! so a copy of the crates that depend on it (the `app lift` stage) carries the tree along.

#![forbid(unsafe_code)]

/// The root of the fixture tree.
pub const DIR: &str = env!("CARGO_MANIFEST_DIR");
