//! Fetch layer of the GroundTruth Rust port: configuration, logging, the guarded HTTP client,
//! caches, circuit breaker, metrics and telemetry, one module per TypeScript file.

#![forbid(unsafe_code)]

// The seam lets fetches reach 127.0.0.1; a release build that turns it on is a mistake.
#[cfg(all(feature = "test-support", not(debug_assertions)))]
compile_error!("gt-net's test-support feature must not be enabled in a release build");

pub mod cache;
pub mod call_signal;
pub mod circuit_breaker;
#[cfg(test)]
mod circuit_tests;
pub mod clock;
pub mod config;
#[cfg(test)]
mod config_tests;
pub mod constants;
mod constants_patterns;
#[cfg(test)]
mod constants_tests;
pub mod content_guards;
#[cfg(test)]
mod content_guards_tests;
mod content_patterns;
pub mod disk_cache;
#[cfg(test)]
mod disk_cache_tests;
pub mod error;
pub mod guard;
pub mod http;
pub mod jsfmt;
#[cfg(test)]
mod jsfmt_tests;
pub mod json_out;
mod jsparse;
#[cfg(test)]
mod kernel_data;
pub mod logger;
#[cfg(feature = "test-support")]
pub mod logger_capture;
#[cfg(test)]
mod logger_tests;
pub mod lru_cache;
#[cfg(test)]
mod lru_tests;
pub mod metrics;
#[cfg(test)]
mod metrics_tests;
#[cfg(test)]
mod outcomes_tests;
pub mod pending;
pub mod ssrf;
pub mod ssrf_policy;
#[cfg(feature = "test-support")]
pub mod stub;
pub mod telemetry;
pub mod telemetry_outcomes;
#[cfg(test)]
mod telemetry_tests;
pub mod testing;
pub mod types;
mod types_results;
#[cfg(test)]
mod types_tests;
#[cfg(feature = "utils")]
pub mod utils_bridge;
