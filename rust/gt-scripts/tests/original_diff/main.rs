//! The port against the original: every script of scripts/ and postinstall.mjs runs under Node
//! from a temp copy of the originals and under gt-scripts on an identical fixture tree, with fake
//! git, gh and npx on PATH. Exit code, stdout, the key line of stderr and every file must agree.
//! A missing node or missing originals fail the run; they never skip it.

mod bins;
mod changelog;
mod harness;
mod post;
mod real;
mod registry;
mod release;
mod stats;
mod stats_fixture;
mod swap;
mod tree;
mod urls;
mod version;
