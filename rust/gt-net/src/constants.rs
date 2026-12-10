//! `src/constants.ts`: names, TTLs, URLs and the settings derived from the configuration.

use crate::config::config;
use std::sync::OnceLock;

pub use crate::constants_patterns::INJECTION_PATTERNS;
/// The `version` in package.json, read at build time by gt-core.
pub use gt_core::SERVER_VERSION;

pub const SERVER_NAME: &str = "GroundTruth";
pub const REGISTRY_BADGE_SIZE: u32 = 795;
pub const TOOL_COUNT: u32 = 14;
pub const CHARS_PER_TOKEN: f64 = 3.8;

pub const JINA_BASE_URL: &str = "https://r.jina.ai";
pub const NPM_REGISTRY_URL: &str = "https://registry.npmjs.org";
pub const PYPI_URL: &str = "https://pypi.org/pypi";
pub const GITHUB_API_URL: &str = "https://api.github.com";
pub const GITHUB_RAW_URL: &str = "https://raw.githubusercontent.com";

const SECOND: f64 = 1000.0;
const MINUTE: f64 = 60.0 * SECOND;
const HOUR: f64 = 60.0 * MINUTE;
const DAY: f64 = 24.0 * HOUR;

/// `CACHE_TTLS`, in milliseconds.
pub mod cache_ttls {
    use super::{DAY, HOUR, MINUTE};

    pub const LLMS_TXT: f64 = 30.0 * MINUTE;
    pub const DOCS_PAGE: f64 = HOUR;
    pub const GITHUB_README: f64 = HOUR;
    pub const GITHUB_RELEASES: f64 = 6.0 * HOUR;
    pub const PACKAGE_METADATA: f64 = HOUR;
    pub const DEVDOCS: f64 = DAY;
    pub const SITEMAP: f64 = DAY;
    pub const CHANGELOG: f64 = 6.0 * HOUR;
    pub const JINA_RESULT: f64 = HOUR;
    pub const SEARCH_RESULT: f64 = 30.0 * MINUTE;
    pub const WEB_SEARCH: f64 = 15.0 * MINUTE;
    pub const RESOLVE: f64 = 2.0 * HOUR;
}

const SYSTEM_DIRS: [&str; 12] = [
    "/etc", "/proc", "/sys", "/dev", "/boot", "/root", "/bin", "/sbin", "/usr", "/var/run", "/run",
    "/var/log",
];

/// The cache directory without HOME: per user, so another user cannot claim the name first.
#[cfg(unix)]
fn tmp_cache_dir() -> String {
    format!("/tmp/.gt-mcp-cache-{}", rustix::process::geteuid().as_raw())
}

/// Windows has no uid: the original's name, which resolves on the current drive.
#[cfg(not(unix))]
fn tmp_cache_dir() -> String {
    "/tmp/.gt-mcp-cache".to_owned()
}

/// The path with `.` and `..` folded away, so `/tmp/../etc` is checked as `/etc`.
fn lexical(raw: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in raw.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    let joined = parts.join("/");
    if raw.starts_with('/') {
        format!("/{joined}")
    } else {
        joined
    }
}

/// `DISK_CACHE_DIR`: GT_CACHE_DIR, else `$HOME/.gt-mcp-cache`, else `/tmp/.gt-mcp-cache-<euid>`. Only an
/// explicit GT_CACHE_DIR is checked against system directories (root's own HOME is a legitimate default).
pub fn resolve_disk_cache_dir(get: &dyn Fn(&str) -> Option<String>) -> Result<String, String> {
    let explicit = get("GT_CACHE_DIR");
    let raw = match &explicit {
        Some(dir) => dir.clone(),
        None => match get("HOME").filter(|home| !home.is_empty()) {
            Some(home) => format!("{home}/.gt-mcp-cache"),
            None => tmp_cache_dir(),
        },
    };
    let norm = lexical(&raw);
    let blocked = SYSTEM_DIRS
        .iter()
        .any(|d| norm == *d || norm.starts_with(&format!("{d}/")));
    if explicit.is_some() && blocked {
        return Err(format!(
            "GT_CACHE_DIR must not point to a system directory: {raw}"
        ));
    }
    Ok(raw)
}

static DISK_CACHE_DIR: OnceLock<String> = OnceLock::new();

/// Checks the cache directory setting; the server calls it with `init_config` at startup.
pub fn init_disk_cache_dir() -> Result<&'static str, String> {
    if let Some(dir) = DISK_CACHE_DIR.get() {
        return Ok(dir);
    }
    let dir = resolve_disk_cache_dir(&|name| {
        std::env::var_os(name).map(|v| v.to_string_lossy().into_owned())
    })?;
    Ok(DISK_CACHE_DIR.get_or_init(|| dir))
}

/// Fixes the cache directory before first use (tests only); false when it was already set.
#[cfg(feature = "test-support")]
pub fn set_disk_cache_dir_for_tests(dir: &str) -> bool {
    DISK_CACHE_DIR.set(dir.to_string()).is_ok()
}

/// The cache directory; the default one when the setting is invalid (startup already reported it).
pub fn disk_cache_dir() -> &'static str {
    static FALLBACK: OnceLock<String> = OnceLock::new();
    init_disk_cache_dir().unwrap_or_else(|_| FALLBACK.get_or_init(tmp_cache_dir))
}

pub fn default_token_limit() -> f64 {
    config().token_limit
}

pub fn max_token_limit() -> f64 {
    config().max_token_limit
}

pub fn cache_ttl_ms() -> f64 {
    config().cache_ttl_ms
}

pub fn fetch_timeout_ms() -> f64 {
    config().fetch_timeout_ms
}

pub fn swr_stale_ttl_ms() -> f64 {
    config().swr_stale_ttl_ms
}

/// How old an expired page may be and still be served while it refreshes in the background:
/// at least a week, so a next-day session starts warm.
pub fn stale_revalidate_max_ms() -> f64 {
    (7.0 * DAY).max(config().swr_stale_ttl_ms)
}

pub fn circuit_breaker_threshold() -> f64 {
    config().circuit_breaker_threshold
}

pub fn circuit_breaker_reset_ms() -> f64 {
    config().circuit_breaker_reset_ms
}

pub fn deep_fetch_max_pages() -> f64 {
    config().deep_fetch_max_pages
}

pub fn deep_fetch_relevance_threshold() -> f64 {
    config().deep_fetch_relevance_threshold
}

pub fn deep_fetch_timeout_ms() -> f64 {
    config().deep_fetch_timeout_ms
}

pub fn max_concurrent_fetches() -> f64 {
    config().max_concurrent_fetches
}

pub fn tool_timeout_ms() -> f64 {
    config().tool_timeout_ms
}
