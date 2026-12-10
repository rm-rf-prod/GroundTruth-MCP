//! The gt_resolve_library, gt_search, gt_dispatch, gt_snippets and gt_examples tools (src/tools/resolve.ts, search.ts,
//! dispatch.ts, snippets.ts, examples.ts, examples-fallback.ts, examples-render.ts), one module per TypeScript file.
//! Each tool has one `handle(args)` that returns the MCP CallToolResult the original handler returns.

#![forbid(unsafe_code)]

pub mod dispatch;
pub mod examples;
pub mod examples_fallback;
pub mod examples_render;
pub mod examples_search;
pub mod resolve;
pub mod search;
pub mod snippets;
mod snippets_rebuild;
pub mod support;

#[cfg(test)]
mod tests;
