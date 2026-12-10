//! Port of the update check of `src/utils/version-check.ts`: the npm registry lookup, the version comparison and the notices.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use gt_core::jsnum::to_number;
use gt_net::constants::{NPM_REGISTRY_URL, SERVER_VERSION, fetch_timeout_ms};
use gt_net::http::request::fetch_with_timeout;

const CHECK_INTERVAL: Duration = Duration::from_secs(3600);

static LATEST: Mutex<Option<(String, Instant)>> = Mutex::new(None);
static PENDING: Mutex<Option<String>> = Mutex::new(None);

/// `/^\d+\.\d+\.\d+/`.
fn looks_like_version(v: &str) -> bool {
    let mut parts = v.splitn(3, '.');
    let digits = |s: Option<&str>| s.is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
    digits(parts.next()) && digits(parts.next()) && parts.next().is_some_and(|s| s.bytes().next().is_some_and(|b| b.is_ascii_digit()))
}

fn cached() -> Option<String> {
    let slot = LATEST.lock().ok()?;
    slot.as_ref().filter(|(_, at)| at.elapsed() < CHECK_INTERVAL).map(|(v, _)| v.clone())
}

/// The newest published version, cached for an hour; any network or shape problem is None.
pub async fn get_latest_version() -> Option<String> {
    if let Some(v) = cached() {
        return Some(v);
    }
    let url = format!("{NPM_REGISTRY_URL}/@groundtruth-mcp/gt-mcp/latest");
    let mut res = fetch_with_timeout(&url, fetch_timeout_ms().min(5000.0), &[("Accept", "application/json")]).await.ok()?;
    if !res.ok() {
        res.discard();
        return None;
    }
    let data = res.json().await.ok()?;
    let version = data["version"].as_str().filter(|v| looks_like_version(v))?.to_string();
    if let Ok(mut slot) = LATEST.lock() {
        *slot = Some((version.clone(), Instant::now()));
    }
    Some(version)
}

fn parse(v: &str) -> [f64; 3] {
    let core = v.strip_prefix('v').unwrap_or(v).split('-').next().unwrap_or_default();
    let mut nums = core.split('.').map(to_number);
    [nums.next().unwrap_or(0.0), nums.next().unwrap_or(0.0), nums.next().unwrap_or(0.0)]
}

pub fn is_newer_version(latest: &str, current: &str) -> bool {
    let (l, c) = (parse(latest), parse(current));
    if !l[0].is_finite() || !c[0].is_finite() {
        return false;
    }
    for (a, b) in l.iter().zip(&c).take(2) {
        if a != b {
            return a > b;
        }
    }
    l[2] > c[2]
}

/// The newer published version, if any.
pub async fn check_for_update() -> Option<String> {
    let latest = get_latest_version().await?;
    is_newer_version(&latest, SERVER_VERSION).then_some(latest)
}

pub fn set_pending_update(version: &str) {
    if let Ok(mut slot) = PENDING.lock() {
        *slot = Some(version.to_string());
    }
}

/// The footer a tool result carries once a newer version is known (empty before).
pub fn update_notice_for_response() -> String {
    let pending = PENDING.lock().ok().and_then(|s| s.clone());
    pending.map_or_else(String::new, |v| {
        format!("\n\n---\n> [UPDATE AVAILABLE] GroundTruth v{v} is out (you have v{SERVER_VERSION}). Restart your MCP client to get the latest version automatically via npx.")
    })
}

pub fn format_update_notice(latest: &str) -> String {
    format!("[UPDATE AVAILABLE] GroundTruth v{latest} is out (you have v{SERVER_VERSION}). Run: npx @groundtruth-mcp/gt-mcp{}", "@latest")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_shapes() {
        assert!(looks_like_version("8.1.2"));
        assert!(looks_like_version("10.0.0-beta.1"));
        assert!(!looks_like_version("8.1"));
        assert!(!looks_like_version("a.b.c"));
        assert!(!looks_like_version(".1.2"));
    }

    #[test]
    fn comparison_follows_the_original() {
        assert!(is_newer_version("8.1.2", "8.1.1"));
        assert!(is_newer_version("v9.0.0", "8.9.9"));
        assert!(!is_newer_version("8.1.1", "8.1.1"));
        assert!(!is_newer_version("8.0.9", "8.1.0"));
        assert!(is_newer_version("8.2.0-beta", "8.1.9"));
        assert!(!is_newer_version("x.1.1", "8.1.1"));
        assert!(!is_newer_version("8.x.1", "8.1.1"));
        assert!(is_newer_version("8.1", "8.0.5"));
    }

    #[test]
    fn notices_carry_the_current_version() {
        assert!(
            format_update_notice("99.0.0")
                .starts_with(&format!("[UPDATE AVAILABLE] GroundTruth v99.0.0 is out (you have v{SERVER_VERSION}). Run: npx "))
        );
        assert!(update_notice_for_response().is_empty() || update_notice_for_response().starts_with("\n\n---\n> [UPDATE AVAILABLE]"));
    }
}
