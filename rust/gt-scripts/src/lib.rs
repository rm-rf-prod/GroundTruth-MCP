//! The scripts/ and postinstall.mjs of the GroundTruth MCP original, ported: the repo tooling that
//! runs at release time (changelog, version, stats, release) and at install time (the install
//! key). Every script is a module with a `run`; scripts/lib/ is the rest of the modules.

#![forbid(unsafe_code)]

pub mod apply_enrichment;
#[cfg(feature = "check-urls")]
pub mod check_urls;
pub mod cli;
pub mod create_release;
pub mod doc_maps;
pub mod enrich_registry;
pub mod env;
pub use gt_scripts_core::error;
pub use gt_scripts_core::fs_scan;
pub use gt_scripts_core::jsjson;
pub use gt_scripts_core::json_msg;
pub use gt_scripts_core::json_parse;
pub use gt_scripts_core::jspath;
pub use gt_scripts_core::jsrepl;
pub mod package_json;
#[cfg(feature = "postinstall")]
pub mod postinstall;
pub mod proc;
pub mod project_stats;
pub mod readme_stats;
pub mod safe_path;
pub use gt_scripts_core::stat_source;
pub use gt_scripts_core::surface_stats;
pub mod swap_private;
#[cfg(any(test, feature = "test-support"))]
pub mod testkit;
pub mod update_changelog;
pub mod update_stats;
pub mod update_version;
pub mod url_list;
pub mod version_sweep;
