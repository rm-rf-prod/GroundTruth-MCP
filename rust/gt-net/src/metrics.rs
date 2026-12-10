//! `src/services/metrics.ts`: per-tool counters, a ring of the last 100 latencies and the Prometheus text.

use crate::clock::now_ms;
use gt_core::js::math_round;
use indexmap::IndexMap;
use std::sync::{LazyLock, Mutex, PoisonError};

const RING_SIZE: usize = 100;
const DURATION_BUCKETS_S: [f64; 9] = [0.01, 0.05, 0.1, 0.5, 1.0, 5.0, 15.0, 30.0, 60.0];

#[derive(Debug, Clone)]
struct ToolMetrics {
    invocations: f64,
    total_ms: f64,
    errors: f64,
    /// Calls that returned without throwing but delivered no content (soft failures).
    unresolved: f64,
    cache_hits: f64,
    cache_misses: f64,
    latencies: Vec<f64>,
    /// Cumulative counts per `DURATION_BUCKETS_S` entry, Prometheus-style.
    buckets: [f64; 9],
}

/// `ToolMetricsSummary`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToolMetricsSummary {
    pub invocations: f64,
    pub p50: f64,
    pub p95: f64,
    pub error_rate: f64,
    pub cache_hit_rate: f64,
}

mod prometheus;

/// The metric store; the module functions use one process-wide instance.
#[derive(Debug, Default)]
pub struct Metrics {
    store: IndexMap<String, ToolMetrics>,
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let index = ((p / 100.0) * sorted.len() as f64).ceil() - 1.0;
    sorted.get(index.max(0.0) as usize).copied().unwrap_or(0.0)
}

impl Metrics {
    pub fn new() -> Self {
        Metrics::default()
    }

    pub fn record_tool_call(
        &mut self,
        tool: &str,
        duration_ms: f64,
        cache_hit: bool,
        error: bool,
        resolved: bool,
    ) {
        let m = self
            .store
            .entry(tool.to_string())
            .or_insert_with(|| ToolMetrics {
                invocations: 0.0,
                total_ms: 0.0,
                errors: 0.0,
                unresolved: 0.0,
                cache_hits: 0.0,
                cache_misses: 0.0,
                latencies: Vec::new(),
                buckets: [0.0; 9],
            });
        m.invocations += 1.0;
        m.total_ms += duration_ms;
        if error {
            m.errors += 1.0;
        } else if !resolved {
            m.unresolved += 1.0;
        }
        let seconds = duration_ms / 1000.0;
        for (le, bucket) in DURATION_BUCKETS_S.iter().zip(m.buckets.iter_mut()) {
            if seconds <= *le {
                *bucket += 1.0;
            }
        }
        if cache_hit {
            m.cache_hits += 1.0;
        } else {
            m.cache_misses += 1.0;
        }
        m.latencies.push(duration_ms);
        if m.latencies.len() > RING_SIZE {
            m.latencies.remove(0);
        }
    }

    /// `getMetricsSummary`, in the order the tools were first seen.
    pub fn summary(&self) -> IndexMap<String, ToolMetricsSummary> {
        let mut result = IndexMap::new();
        for (tool, m) in &self.store {
            let mut sorted = m.latencies.clone();
            sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let cache_ops = m.cache_hits + m.cache_misses;
            let rate = |part: f64, whole: f64| {
                if whole > 0.0 {
                    math_round((part / whole) * 100.0) / 100.0
                } else {
                    0.0
                }
            };
            result.insert(
                tool.clone(),
                ToolMetricsSummary {
                    invocations: m.invocations,
                    p50: percentile(&sorted, 50.0),
                    p95: percentile(&sorted, 95.0),
                    error_rate: rate(m.errors, m.invocations),
                    cache_hit_rate: rate(m.cache_hits, cache_ops),
                },
            );
        }
        result
    }

    pub fn reset(&mut self) {
        self.store.clear();
    }
}

static START_TIME: LazyLock<f64> = LazyLock::new(now_ms);

/// Starts the uptime clock; the server calls it first thing, as the original does at import.
pub fn mark_start() {
    LazyLock::force(&START_TIME);
}

fn store<R>(f: impl FnOnce(&mut Metrics) -> R) -> R {
    static STORE: Mutex<Option<Metrics>> = Mutex::new(None);
    f(STORE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get_or_insert_with(Metrics::new))
}

pub fn record_tool_call(
    tool: &str,
    duration_ms: f64,
    cache_hit: bool,
    error: bool,
    resolved: bool,
) {
    store(|m| m.record_tool_call(tool, duration_ms, cache_hit, error, resolved));
}

pub fn get_metrics_summary() -> IndexMap<String, ToolMetricsSummary> {
    store(|m| m.summary())
}

pub fn get_uptime_seconds() -> f64 {
    ((now_ms() - *START_TIME) / 1000.0).floor()
}

pub fn format_prometheus() -> String {
    let uptime = get_uptime_seconds();
    store(|m| m.format_prometheus(uptime))
}

pub fn reset_metrics() {
    store(Metrics::reset);
}
