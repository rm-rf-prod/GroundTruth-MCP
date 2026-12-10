//! Pure parts of the scripts port (surface stats, JSON and file scan helpers): no file writes, no spawned programs

#![forbid(unsafe_code)]

pub mod error;
pub mod fs_scan;
pub mod jsjson;
pub mod json_msg;
pub mod json_parse;
pub mod json_scan;
pub mod jspath;
pub mod jsrepl;
pub mod stat_source;
pub mod surface_stats;
#[cfg(any(test, feature = "test-support"))]
pub mod testkit;
