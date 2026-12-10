//! The gt_audit and gt_auto_scan tools (src/tools/audit*.ts, auto-scan*.ts), one module per TypeScript file.
//! Each tool has one `handle(args)` that returns the MCP CallToolResult the original handler returns.

#![forbid(unsafe_code)]

pub mod audit;
pub mod audit_fixes;
pub mod audit_report;
pub mod audit_scan;
pub mod auto_scan;
pub mod auto_scan_fetch;
pub mod auto_scan_report;
pub mod support;

#[cfg(test)]
mod audit_scan_tests;
