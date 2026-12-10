use crate::kernel_data::{same, section, steps};
use crate::telemetry_outcomes::{InvocationOutcome, Outcomes};
use serde_json::{Value, json, to_value};

fn outcome_of(v: &Value) -> InvocationOutcome {
    InvocationOutcome {
        tool: v["tool"].as_str().unwrap_or("").to_string(),
        request_id: v["requestId"].as_str().unwrap_or("").to_string(),
        ts: v["ts"].as_f64().unwrap_or(f64::NAN),
        duration_ms: v["durationMs"].as_f64().unwrap_or(f64::NAN),
        success: v["success"].as_bool().unwrap_or(false),
        cache_hit: v["cacheHit"].as_bool().unwrap_or(false),
        resolved: v["resolved"].as_bool().unwrap_or(false),
        error: v["error"].as_str().map(str::to_string),
    }
}

#[test]
fn replays_the_original_step_by_step() {
    let mut window = Outcomes::new();
    let mut summaries = 0;
    for (index, (step, expected)) in steps(section("outcomes")).enumerate() {
        match step["op"].as_str().unwrap_or("") {
            "push" => window.push(outcome_of(&step["outcome"])),
            "summary" => {
                summaries += 1;
                let got = to_value(window.summary()).unwrap_or(Value::Null);
                assert!(
                    same(&got, expected),
                    "summary at step {index}: {got} against {expected}"
                );
            }
            "recent" => {
                let list = window.recent();
                let end = |o: Option<&InvocationOutcome>| {
                    o.map_or(Value::Null, |o| to_value(o).unwrap_or(Value::Null))
                };
                let got = json!({ "len": list.len(), "first": end(list.first()), "last": end(list.last()) });
                assert!(same(&got, expected), "recent at step {index}");
            }
            "reset" => window.reset(),
            other => panic!("unknown op {other}"),
        }
    }
    assert!(summaries > 30);
}

#[test]
fn an_empty_window_reports_full_success() {
    let s = Outcomes::new().summary();
    assert_eq!(
        (s.total_calls, s.success_rate, s.resolve_rate, s.error_rate),
        (0, 1.0, 1.0, 0.0)
    );
    assert!(s.by_tool.is_empty());
}
