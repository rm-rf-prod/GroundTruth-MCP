use crate::constants::SERVER_VERSION;
use crate::kernel_data::{same, section, steps};
use crate::metrics::{Metrics, ToolMetricsSummary};
use gt_core::js::number;
use indexmap::IndexMap;
use serde_json::{Map, Value};

fn summary_json(summary: &IndexMap<String, ToolMetricsSummary>) -> Value {
    let mut map = Map::new();
    for (tool, m) in summary {
        let mut one = Map::new();
        one.insert("invocations".into(), number(m.invocations));
        one.insert("p50".into(), number(m.p50));
        one.insert("p95".into(), number(m.p95));
        one.insert("errorRate".into(), number(m.error_rate));
        one.insert("cacheHitRate".into(), number(m.cache_hit_rate));
        map.insert(tool.clone(), Value::Object(one));
    }
    Value::Object(map)
}

#[test]
fn replays_the_original_step_by_step() {
    let data = section("metrics");
    let start = data["startTime"].as_f64().unwrap_or(f64::NAN);
    let mut metrics = Metrics::new();
    let (mut summaries, mut texts) = (0, 0);
    for (index, (step, expected)) in steps(data).enumerate() {
        match step["op"].as_str().unwrap_or("") {
            "record" => metrics.record_tool_call(
                step["tool"].as_str().unwrap_or(""),
                step["ms"].as_f64().unwrap_or(f64::NAN),
                step["hit"].as_bool().unwrap_or(false),
                step["err"].as_bool().unwrap_or(false),
                step["res"].as_bool().unwrap_or(true),
            ),
            "summary" => {
                summaries += 1;
                assert!(
                    same(&summary_json(&metrics.summary()), expected),
                    "summary at step {index}"
                );
            }
            "prom" => {
                texts += 1;
                let uptime = ((step["now"].as_f64().unwrap_or(f64::NAN) - start) / 1000.0).floor();
                assert_eq!(
                    Some(metrics.format_prometheus(uptime).as_str()),
                    expected.as_str(),
                    "prometheus at step {index}"
                );
            }
            "reset" => metrics.reset(),
            other => panic!("unknown op {other}"),
        }
    }
    assert!(summaries > 5 && texts > 5);
}

#[test]
fn the_ring_keeps_the_last_100_latencies() {
    let mut m = Metrics::new();
    for i in 0..250 {
        m.record_tool_call("t", f64::from(i), false, false, true);
    }
    let s = m.summary();
    assert_eq!(s["t"].invocations, 250.0);
    assert_eq!(s["t"].p50, 199.0);
    assert_eq!(s["t"].p95, 244.0);
}

#[test]
fn unresolved_counts_only_calls_that_did_not_fail() {
    let mut m = Metrics::new();
    m.record_tool_call("t", 5.0, false, true, false);
    m.record_tool_call("t", 5.0, false, false, false);
    let text = m.format_prometheus(0.0);
    assert!(text.contains("gt_tool_unresolved_total{tool=\"t\"} 1\n"));
    assert!(text.contains("gt_tool_errors_total{tool=\"t\"} 1\n"));
    assert!(text.ends_with(&format!(
        "gt_build_info{{version=\"{SERVER_VERSION}\"}} 1\n"
    )));
}
