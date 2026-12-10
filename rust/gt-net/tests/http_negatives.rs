//! The negative caches replayed against a trace of the original (tests/data/negatives-expected.json, made by
//! tools/gen-negatives-expected.mts), and the retry policy.

use gt_net::http::negative_cache::{
    Negatives, RETRYABLE_STATUS, backoff_delay_ms, backoff_delay_with, breaks_negotiation,
    clear_negative_cache, is_known_missing, is_oversize, is_retryable_status,
    remember_broken_negotiation, remember_missing, remember_oversize,
};
use serde_json::Value;

#[test]
fn negatives_replay_the_original_trace() {
    let data: Value =
        serde_json::from_str(include_str!("data/negatives-expected.json")).expect("trace");
    let (ops, out) = (
        data["ops"].as_array().expect("ops"),
        data["out"].as_array().expect("out"),
    );
    assert_eq!(ops.len(), out.len());
    let mut state = Negatives::new();
    let mut trues = 0;
    for (i, (op, want)) in ops.iter().zip(out).enumerate() {
        let (url, at) = (
            op["url"].as_str().expect("url"),
            op["at"].as_f64().expect("at"),
        );
        match op["op"].as_str().expect("op") {
            "missing+" => state.remember_missing(url, at),
            "oversize+" => state.remember_oversize(url, at),
            "broken+" => state.remember_broken_negotiation(url),
            "clear" => state.clear(),
            "missing?" => assert_eq!(
                Some(state.is_known_missing(url, at)),
                want.as_bool(),
                "op {i} {op}"
            ),
            "oversize?" => assert_eq!(
                Some(state.is_oversize(url, at)),
                want.as_bool(),
                "op {i} {op}"
            ),
            "broken?" => assert_eq!(
                Some(state.breaks_negotiation(url)),
                want.as_bool(),
                "op {i} {op}"
            ),
            other => panic!("unknown op {other}"),
        }
        trues += usize::from(want.as_bool() == Some(true));
    }
    assert_eq!(trues, 30);
}

#[test]
fn process_wide_functions_use_the_real_clock() {
    clear_negative_cache();
    let url = "https://negatives.test/page";
    assert!(!is_known_missing(url) && !is_oversize(url) && !breaks_negotiation(url));
    remember_missing(url);
    remember_oversize(url);
    remember_broken_negotiation(url);
    assert!(
        is_known_missing(url)
            && is_oversize(url)
            && breaks_negotiation("https://negatives.test/other")
    );
    clear_negative_cache();
    assert!(!is_known_missing(url) && !is_oversize(url) && !breaks_negotiation(url));
}

#[test]
fn only_rate_limits_and_gateway_errors_retry() {
    assert_eq!(RETRYABLE_STATUS, [429, 500, 502, 503, 504]);
    for status in 100..600 {
        assert_eq!(
            is_retryable_status(status),
            RETRYABLE_STATUS.contains(&status),
            "{status}"
        );
    }
}

#[test]
fn backoff_is_full_jitter_exponential() {
    // Math.floor(unit * Math.min(cap, base * 2 ** attempt))
    assert_eq!(backoff_delay_with(0, 1000.0, 8000.0, 0.5), 500.0);
    assert_eq!(backoff_delay_with(2, 1000.0, 8000.0, 0.999), 3996.0);
    assert_eq!(backoff_delay_with(3, 1000.0, 8000.0, 0.999), 7992.0);
    assert_eq!(backoff_delay_with(9, 1000.0, 8000.0, 0.75), 6000.0);
    assert_eq!(backoff_delay_with(1, 1000.0, 8000.0, 0.0), 0.0);
    assert_eq!(backoff_delay_with(0, 1000.0, 8000.0, 0.0007), 0.0);
    for attempt in 0..6 {
        let ceiling = 8000f64.min(1000.0 * 2f64.powi(attempt));
        let draws: Vec<f64> = (0..200)
            .map(|_| backoff_delay_ms(attempt as u32, 1000.0, 8000.0))
            .collect();
        assert!(
            draws
                .iter()
                .all(|d| *d >= 0.0 && *d < ceiling && d.fract() == 0.0)
        );
        assert!(
            draws.iter().any(|d| *d != draws[0]),
            "attempt {attempt} has jitter"
        );
    }
}
