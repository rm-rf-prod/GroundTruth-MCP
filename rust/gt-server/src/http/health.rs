//! The /health document: status, uptime and the counters of the layers below.

use gt_net::cache::doc_cache;
use gt_net::circuit_breaker::get_circuit_summary;
use gt_net::constants::{SERVER_VERSION, TOOL_COUNT, disk_cache_dir};
use gt_net::json_out::stringify;
use gt_net::metrics::get_uptime_seconds;
use gt_net::telemetry::get_invocation_summary;
use rustix::fs::{Access, access};
use serde_json::{Value, json};

/// Real disk-cache check: the dir exists (or can be created) and this process can write to it.
async fn disk_cache_writable() -> bool {
    let dir = disk_cache_dir();
    tokio::fs::create_dir_all(dir).await.is_ok() && access(dir, Access::WRITE_OK).is_ok()
}

pub async fn payload() -> String {
    let disk = disk_cache_writable().await;
    let circuits = get_circuit_summary();
    // INFALLIBLE: the summary holds plain numbers and strings.
    let telemetry = serde_json::to_value(get_invocation_summary()).unwrap_or(Value::Null);
    stringify(&json!({
        "status": if disk { "ok" } else { "degraded" },
        "uptime": get_uptime_seconds(),
        "version": SERVER_VERSION,
        "tools": TOOL_COUNT,
        "registryEntries": gt_registry::entries().len(),
        "cache": {"memoryEntries": doc_cache().size(), "diskInitialized": disk},
        "circuitBreakers": {"open": circuits.open, "halfOpen": circuits.half_open, "closed": circuits.closed},
        "telemetry": telemetry,
    }))
}
