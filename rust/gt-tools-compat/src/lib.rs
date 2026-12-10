//! The gt_compat, gt_migration and gt_changelog tools (src/tools/compat.ts, migration.ts, changelog.ts). One module per
//! TypeScript file; each tool has one `handle(args)` that returns the MCP CallToolResult the original handler returns.

#![forbid(unsafe_code)]

pub mod changelog;
pub mod compat;
pub mod migration;
pub mod migration_target;
