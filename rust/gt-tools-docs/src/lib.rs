//! The gt_get_docs, gt_compare and gt_batch_resolve tools (src/tools/docs.ts, compare.ts, batch-resolve.ts) and the
//! report helpers later tools call: resolve-format (gt_resolve_library), snippets-report and snippets-resolve
//! (gt_snippets), best-practices-report (gt_best_practices). One module per TypeScript file; each tool has one
//! `handle(args)` that returns the MCP CallToolResult the original handler returns.

#![forbid(unsafe_code)]

pub mod batch_resolve;
pub mod best_practices_report;
pub mod compare;
pub mod docs;
pub mod docs_evidence;
pub mod docs_fetch;
pub mod docs_links;
pub mod docs_pinned;
pub mod docs_report;
pub mod docs_resolve;
pub mod resolve_format;
pub mod snippets_report;
pub mod snippets_resolve;
pub mod support;

#[cfg(test)]
mod tests;
