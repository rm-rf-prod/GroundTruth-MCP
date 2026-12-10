use crate::call_signal::{CallSignal, run_with_call_signal};
use crate::config::{LogFormat, LogLevel};
use crate::kernel_data::{same, section};
use crate::logger::{LogSettings, render};
use crate::telemetry::{
    finish_at, finish_entry, get_recent_outcomes, start_at, start_entry, with_telemetry,
};
use serde_json::{Value, json, to_value};
use std::time::Duration;

const SETTINGS: LogSettings = LogSettings {
    level: LogLevel::Debug,
    format: LogFormat::Text,
};

fn line(entry: &crate::logger::LogEntry, request_id: &str) -> String {
    render(entry, SETTINGS, "")
        .unwrap_or_default()
        .replace(request_id, "XXXXXXXX")
}

#[test]
fn start_and_end_match_the_original() {
    let data = section("telemetry");
    let cases = data["steps"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let results = data["results"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    assert_eq!(cases.len(), 5);
    for (case, expected) in cases.iter().zip(results) {
        let tool = case["tool"].as_str().unwrap_or("");
        let hash = (tool == "gt_y").then_some("hash1");
        let ctx = start_at(tool, hash, case["start"].as_f64().unwrap_or(f64::NAN));
        ctx.set_cache_hit(case["hit"].as_bool().unwrap_or(false));
        ctx.set_resolved(case["resolved"].as_bool().unwrap_or(false));
        let end = case["end"].as_f64().unwrap_or(f64::NAN);
        let error = case["error"].as_str().map(str::to_string);
        let result = finish_at(&ctx, error.is_none(), error.clone(), end);
        let want = &expected["result"];
        assert_eq!(Some(result.duration_ms), want["durationMs"].as_f64());
        assert_eq!(Some(result.success), want["success"].as_bool());
        assert_eq!(Some(result.cache_hit), want["cacheHit"].as_bool());
        assert_eq!(Some(result.resolved), want["resolved"].as_bool());
        assert_eq!(result.error.as_deref(), want["error"].as_str());
        let logs = [
            line(&start_entry(&ctx), &ctx.request_id),
            line(
                &finish_entry(&ctx, result.success, result.duration_ms, error.as_deref()),
                &ctx.request_id,
            ),
        ];
        let logged: Vec<&str> = expected["logs"]
            .as_array()
            .map(|l| l.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        assert_eq!(logs.iter().map(String::as_str).collect::<Vec<_>>(), logged);
        let mut outcome = get_recent_outcomes()
            .into_iter()
            .rev()
            .find(|o| o.request_id == ctx.request_id)
            .expect("outcome kept");
        outcome.request_id = "X".to_string();
        assert!(
            same(
                &to_value(&outcome).unwrap_or(Value::Null),
                &expected["outcome"]
            ),
            "{tool}"
        );
        assert_eq!(ctx.input_hash.as_deref(), expected["hasInputHash"].as_str());
    }
}

fn outcomes_of(tool: &str) -> Vec<(bool, Option<String>)> {
    get_recent_outcomes()
        .into_iter()
        .filter(|o| o.tool == tool)
        .map(|o| (o.success, o.error))
        .collect()
}

#[tokio::test]
async fn with_telemetry_records_success_and_error_and_returns_the_result() {
    let ok: Result<u8, String> = with_telemetry("wt_ok", None, |ctx| async move {
        ctx.set_cache_hit(true);
        ctx.set_resolved(true);
        Ok(7)
    })
    .await;
    assert_eq!(ok, Ok(7));
    let failed: Result<u8, String> =
        with_telemetry("wt_err", None, |_| async { Err("nope".to_string()) }).await;
    assert_eq!(failed, Err("nope".to_string()));
    assert_eq!(outcomes_of("wt_ok"), vec![(true, None)]);
    assert_eq!(
        outcomes_of("wt_err"),
        vec![(false, Some("nope".to_string()))]
    );
    let kept = get_recent_outcomes()
        .into_iter()
        .find(|o| o.tool == "wt_ok")
        .expect("kept");
    assert!(kept.cache_hit && kept.resolved);
}

#[tokio::test]
async fn an_abort_is_recorded_at_once_and_the_late_result_is_ignored() {
    let signal = CallSignal::new();
    let trigger = signal.clone();
    let result: Result<u8, String> = run_with_call_signal(
        signal,
        with_telemetry("wt_abort", None, |_| async move {
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(20)).await;
                trigger.abort();
            });
            tokio::time::sleep(Duration::from_millis(120)).await;
            Ok(1)
        }),
    )
    .await;
    assert_eq!(result, Ok(1));
    assert_eq!(
        outcomes_of("wt_abort"),
        vec![(
            false,
            Some("aborted: tool deadline or client cancel".to_string())
        )]
    );
}

#[tokio::test]
async fn a_signal_aborted_before_the_call_does_not_record_an_abort() {
    let signal = CallSignal::new();
    signal.abort();
    let result: Result<u8, String> =
        run_with_call_signal(signal, with_telemetry("wt_pre", None, |_| async { Ok(2) })).await;
    assert_eq!(result, Ok(2));
    assert_eq!(outcomes_of("wt_pre"), vec![(true, None)]);
    assert!(json!(null).is_null());
}
