//! `src/config.ts`: every GT_* setting read once from the environment. The original throws at
//! import on a bad value; here `init_config` returns the same message and the server must stop on it.

use crate::jsparse::{parse_float, parse_int};
use gt_core::js::number_to_string;
use std::sync::{LazyLock, OnceLock};

/// A lookup of environment variables (`process.env[name]`).
pub type Lookup<'a> = &'a dyn Fn(&str) -> Option<String>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    Json,
    Text,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    pub fn name(self) -> &'static str {
        match self {
            LogLevel::Debug => "debug",
            LogLevel::Info => "info",
            LogLevel::Warn => "warn",
            LogLevel::Error => "error",
        }
    }
}

/// `GTConfig`. Numbers stay `f64` as in JS: a setting may be any integer at or above its minimum.
#[derive(Debug, Clone, PartialEq)]
pub struct GtConfig {
    pub token_limit: f64,
    pub max_token_limit: f64,
    pub cache_ttl_ms: f64,
    pub fetch_timeout_ms: f64,
    pub deep_fetch_max_pages: f64,
    pub deep_fetch_relevance_threshold: f64,
    pub deep_fetch_timeout_ms: f64,
    pub max_concurrent_fetches: f64,
    pub tool_timeout_ms: f64,
    pub swr_stale_ttl_ms: f64,
    pub circuit_breaker_threshold: f64,
    pub circuit_breaker_reset_ms: f64,
    pub log_format: LogFormat,
    pub log_level: LogLevel,
    pub http_port: Option<String>,
    /// GT_NO_UPDATE_CHECK=1: no registry check, no update notice.
    pub no_update_check: bool,
}

fn int_env(get: Lookup, name: &str, fallback: f64, min: f64) -> Result<f64, String> {
    let Some(raw) = get(name) else {
        return Ok(fallback);
    };
    let parsed = parse_int(&raw, 10);
    if !parsed.is_finite() || parsed < min {
        return Err(format!(
            "Invalid {name}: \"{raw}\" -- must be an integer >= {}",
            number_to_string(min)
        ));
    }
    Ok(parsed)
}

fn float_env(get: Lookup, name: &str, fallback: f64, min: f64, max: f64) -> Result<f64, String> {
    let Some(raw) = get(name) else {
        return Ok(fallback);
    };
    let parsed = parse_float(&raw);
    if !parsed.is_finite() || parsed < min || parsed > max {
        return Err(format!(
            "Invalid {name}: \"{raw}\" -- must be a number between {} and {}",
            number_to_string(min),
            number_to_string(max)
        ));
    }
    Ok(parsed)
}

fn enum_env<T: Copy>(
    get: Lookup,
    name: &str,
    fallback: T,
    allowed: &[(&str, T)],
) -> Result<T, String> {
    let Some(raw) = get(name) else {
        return Ok(fallback);
    };
    match allowed.iter().find(|(label, _)| *label == raw) {
        Some((_, value)) => Ok(*value),
        None => {
            let labels: Vec<&str> = allowed.iter().map(|(label, _)| *label).collect();
            Err(format!(
                "Invalid {name}: \"{raw}\" -- must be one of: {}",
                labels.join(", ")
            ))
        }
    }
}

impl GtConfig {
    /// Reads every setting through `get`, failing on the first invalid one in the original's order.
    pub fn from_lookup(get: Lookup) -> Result<GtConfig, String> {
        Ok(GtConfig {
            token_limit: int_env(get, "GT_TOKEN_LIMIT", 8000.0, 0.0)?,
            max_token_limit: int_env(get, "GT_MAX_TOKEN_LIMIT", 20000.0, 0.0)?,
            cache_ttl_ms: int_env(get, "GT_CACHE_TTL_MS", 1_800_000.0, 0.0)?,
            fetch_timeout_ms: int_env(get, "GT_FETCH_TIMEOUT_MS", 15_000.0, 1.0)?,
            deep_fetch_max_pages: int_env(get, "GT_DEEP_FETCH_MAX_PAGES", 8.0, 1.0)?,
            deep_fetch_relevance_threshold: float_env(
                get,
                "GT_DEEP_FETCH_RELEVANCE_THRESHOLD",
                0.3,
                0.0,
                1.0,
            )?,
            deep_fetch_timeout_ms: int_env(get, "GT_DEEP_FETCH_TIMEOUT_MS", 25_000.0, 1.0)?,
            max_concurrent_fetches: int_env(get, "GT_MAX_CONCURRENT_FETCHES", 12.0, 1.0)?,
            tool_timeout_ms: int_env(get, "GT_TOOL_TIMEOUT_MS", 55_000.0, 1.0)?,
            swr_stale_ttl_ms: int_env(get, "GT_SWR_STALE_TTL_MS", 3_600_000.0, 1.0)?,
            circuit_breaker_threshold: int_env(get, "GT_CIRCUIT_BREAKER_THRESHOLD", 3.0, 1.0)?,
            circuit_breaker_reset_ms: int_env(get, "GT_CIRCUIT_BREAKER_RESET_MS", 60_000.0, 1.0)?,
            log_format: enum_env(
                get,
                "GT_LOG_FORMAT",
                LogFormat::Text,
                &[("json", LogFormat::Json), ("text", LogFormat::Text)],
            )?,
            log_level: enum_env(
                get,
                "GT_LOG_LEVEL",
                LogLevel::Info,
                &[
                    ("debug", LogLevel::Debug),
                    ("info", LogLevel::Info),
                    ("warn", LogLevel::Warn),
                    ("error", LogLevel::Error),
                ],
            )?,
            http_port: get("GT_HTTP_PORT"),
            no_update_check: get("GT_NO_UPDATE_CHECK").as_deref() == Some("1"),
        })
    }

    /// The process environment.
    pub fn from_env() -> Result<GtConfig, String> {
        GtConfig::from_lookup(&|name| {
            std::env::var_os(name).map(|v| v.to_string_lossy().into_owned())
        })
    }
}

static CONFIG: OnceLock<GtConfig> = OnceLock::new();

static DEFAULTS: LazyLock<GtConfig> = LazyLock::new(|| {
    // INFALLIBLE: with no variable set every default is valid.
    GtConfig::from_lookup(&|_| None).expect("defaults are valid")
});

/// Validates and stores the configuration; call it first thing at startup and stop on the error.
pub fn init_config() -> Result<&'static GtConfig, String> {
    if let Some(config) = CONFIG.get() {
        return Ok(config);
    }
    let config = GtConfig::from_env()?;
    Ok(CONFIG.get_or_init(|| config))
}

/// The stored configuration; the defaults when `init_config` was never called or failed.
pub fn config() -> &'static GtConfig {
    init_config().unwrap_or(&DEFAULTS)
}
