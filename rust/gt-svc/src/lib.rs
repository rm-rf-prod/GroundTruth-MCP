//! The search, library-resolution, intent-routing and snippet-indexing logic of `src/services/`, as a plain library the
//! unit shells (search-rs, resolve-rs, services-rs) and the tools call (ADR-014).

#![forbid(unsafe_code)]

pub mod best_practices;
pub mod changelog_sources;
pub mod compat_sources;
pub mod hosts;
pub mod intent;
pub mod intent_router;
pub mod intent_router_input;
pub mod migration_sources;
pub mod resolve;
pub mod search;
pub mod snippet_store;
pub mod snippets;
pub mod util;
