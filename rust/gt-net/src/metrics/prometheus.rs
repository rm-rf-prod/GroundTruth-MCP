//! `formatPrometheus`: the metrics in the Prometheus text format.

use super::{DURATION_BUCKETS_S, Metrics, ToolMetricsSummary};
use crate::constants::SERVER_VERSION;
use gt_core::js::number_to_string;

impl Metrics {
    /// `formatPrometheus` with the uptime given in whole seconds.
    pub fn format_prometheus(&self, uptime_seconds: f64) -> String {
        let n = number_to_string;
        let summary = self.summary();
        let mut lines: Vec<String> = Vec::new();
        let mut section = |help: &str, name: &str, kind: &str, rows: Vec<String>| {
            lines.push(format!("# HELP {name} {help}"));
            lines.push(format!("# TYPE {name} {kind}"));
            lines.extend(rows);
        };
        let per_tool =
            |value: &dyn Fn(&str, &ToolMetricsSummary) -> f64, name: &str| -> Vec<String> {
                summary
                    .iter()
                    .map(|(tool, m)| format!("{name}{{tool=\"{tool}\"}} {}", n(value(tool, m))))
                    .collect()
            };
        section(
            "Total invocations per tool",
            "gt_tool_invocations_total",
            "counter",
            per_tool(&|_, m| m.invocations, "gt_tool_invocations_total"),
        );
        let errors =
            |tool: &str, _: &ToolMetricsSummary| self.store.get(tool).map_or(0.0, |m| m.errors);
        section(
            "Total errors per tool",
            "gt_tool_errors_total",
            "counter",
            per_tool(&errors, "gt_tool_errors_total"),
        );
        let unresolved: Vec<String> = self
            .store
            .iter()
            .map(|(tool, m)| {
                format!(
                    "gt_tool_unresolved_total{{tool=\"{tool}\"}} {}",
                    n(m.unresolved)
                )
            })
            .collect();
        section(
            "Calls that returned without error but delivered no content",
            "gt_tool_unresolved_total",
            "counter",
            unresolved,
        );
        let mut histogram = Vec::new();
        for (tool, m) in &self.store {
            for (le, count) in DURATION_BUCKETS_S.iter().zip(m.buckets) {
                histogram.push(format!(
                    "gt_tool_duration_seconds_bucket{{tool=\"{tool}\",le=\"{}\"}} {}",
                    n(*le),
                    n(count)
                ));
            }
            histogram.push(format!(
                "gt_tool_duration_seconds_bucket{{tool=\"{tool}\",le=\"+Inf\"}} {}",
                n(m.invocations)
            ));
            histogram.push(format!(
                "gt_tool_duration_seconds_sum{{tool=\"{tool}\"}} {}",
                n(m.total_ms / 1000.0)
            ));
            histogram.push(format!(
                "gt_tool_duration_seconds_count{{tool=\"{tool}\"}} {}",
                n(m.invocations)
            ));
        }
        section(
            "Tool call duration in seconds",
            "gt_tool_duration_seconds",
            "histogram",
            histogram,
        );
        section(
            "Median latency per tool",
            "gt_tool_latency_p50_ms",
            "gauge",
            per_tool(&|_, m| m.p50, "gt_tool_latency_p50_ms"),
        );
        section(
            "95th percentile latency per tool",
            "gt_tool_latency_p95_ms",
            "gauge",
            per_tool(&|_, m| m.p95, "gt_tool_latency_p95_ms"),
        );
        section(
            "Cache hit rate per tool",
            "gt_tool_cache_hit_rate",
            "gauge",
            per_tool(&|_, m| m.cache_hit_rate, "gt_tool_cache_hit_rate"),
        );
        section(
            "Server uptime in seconds",
            "gt_uptime_seconds",
            "gauge",
            vec![format!("gt_uptime_seconds {}", n(uptime_seconds))],
        );
        section(
            "Server build information",
            "gt_build_info",
            "gauge",
            vec![format!("gt_build_info{{version=\"{SERVER_VERSION}\"}} 1")],
        );
        lines.join("\n") + "\n"
    }
}
