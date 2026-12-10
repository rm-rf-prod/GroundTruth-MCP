use crate::config::*;
use std::collections::HashMap;

fn with(pairs: &[(&str, &str)]) -> Result<GtConfig, String> {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(k, v)| ((*k).into(), (*v).into()))
        .collect();
    GtConfig::from_lookup(&|name| map.get(name).cloned())
}

#[test]
fn defaults_match_the_original() {
    let c = with(&[]).unwrap();
    assert_eq!(
        (c.token_limit, c.max_token_limit, c.cache_ttl_ms),
        (8000.0, 20000.0, 1_800_000.0)
    );
    assert_eq!(
        (
            c.fetch_timeout_ms,
            c.deep_fetch_max_pages,
            c.deep_fetch_timeout_ms
        ),
        (15_000.0, 8.0, 25_000.0)
    );
    assert_eq!(
        (
            c.max_concurrent_fetches,
            c.tool_timeout_ms,
            c.swr_stale_ttl_ms
        ),
        (12.0, 55_000.0, 3_600_000.0)
    );
    assert_eq!(
        (c.circuit_breaker_threshold, c.circuit_breaker_reset_ms),
        (3.0, 60_000.0)
    );
    assert_eq!(c.deep_fetch_relevance_threshold, 0.3);
    assert_eq!(
        (c.log_format, c.log_level),
        (LogFormat::Text, LogLevel::Info)
    );
    assert_eq!((c.http_port, c.no_update_check), (None, false));
}

#[test]
fn values_are_read_as_prefixes() {
    let c = with(&[
        ("GT_FETCH_TIMEOUT_MS", "2500ms"),
        ("GT_DEEP_FETCH_RELEVANCE_THRESHOLD", "0.5x"),
        ("GT_LOG_LEVEL", "debug"),
        ("GT_LOG_FORMAT", "json"),
        ("GT_HTTP_PORT", "8080"),
        ("GT_NO_UPDATE_CHECK", "1"),
    ])
    .unwrap();
    assert_eq!(c.fetch_timeout_ms, 2500.0);
    assert_eq!(c.deep_fetch_relevance_threshold, 0.5);
    assert_eq!(
        (c.log_level, c.log_format),
        (LogLevel::Debug, LogFormat::Json)
    );
    assert_eq!(c.http_port.as_deref(), Some("8080"));
    assert!(c.no_update_check);
    assert!(
        !with(&[("GT_NO_UPDATE_CHECK", "true")])
            .unwrap()
            .no_update_check
    );
}

#[test]
fn invalid_values_give_the_original_messages() {
    assert_eq!(
        with(&[("GT_FETCH_TIMEOUT_MS", "0")]).unwrap_err(),
        "Invalid GT_FETCH_TIMEOUT_MS: \"0\" -- must be an integer >= 1"
    );
    assert_eq!(
        with(&[("GT_TOKEN_LIMIT", "-1")]).unwrap_err(),
        "Invalid GT_TOKEN_LIMIT: \"-1\" -- must be an integer >= 0"
    );
    assert_eq!(
        with(&[("GT_MAX_CONCURRENT_FETCHES", "abc")]).unwrap_err(),
        "Invalid GT_MAX_CONCURRENT_FETCHES: \"abc\" -- must be an integer >= 1"
    );
    assert_eq!(
        with(&[("GT_DEEP_FETCH_RELEVANCE_THRESHOLD", "1.5")]).unwrap_err(),
        "Invalid GT_DEEP_FETCH_RELEVANCE_THRESHOLD: \"1.5\" -- must be a number between 0 and 1"
    );
    assert_eq!(
        with(&[("GT_LOG_LEVEL", "loud")]).unwrap_err(),
        "Invalid GT_LOG_LEVEL: \"loud\" -- must be one of: debug, info, warn, error"
    );
    assert_eq!(
        with(&[("GT_LOG_FORMAT", "xml")]).unwrap_err(),
        "Invalid GT_LOG_FORMAT: \"xml\" -- must be one of: json, text"
    );
    assert_eq!(
        with(&[("GT_TOKEN_LIMIT", "")]).unwrap_err(),
        "Invalid GT_TOKEN_LIMIT: \"\" -- must be an integer >= 0"
    );
}

#[test]
fn the_first_bad_value_in_declaration_order_wins() {
    let err = with(&[("GT_LOG_LEVEL", "x"), ("GT_TOOL_TIMEOUT_MS", "0")]).unwrap_err();
    assert!(err.starts_with("Invalid GT_TOOL_TIMEOUT_MS"));
}
