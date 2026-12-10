//! The gt_best_practices tool (src/tools/best-practices.ts): one `handle(args)` that returns the MCP CallToolResult the
//! original handler returns. The reading of the target, the fetch and the weak-evidence escalation live in
//! `gt_svc::best_practices`; the report is `gt_tools_docs::best_practices_report`.

#![forbid(unsafe_code)]

pub mod best_practices;

pub use gt_svc::best_practices::race::race_urls;
