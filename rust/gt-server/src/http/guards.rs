//! Host, Origin and bearer checks of the HTTP server (SDK `validateHostHeader` / `validateOriginHeader`).

use sha2::{Digest, Sha256};
use url::Url;

/// `localhostAllowedHostnames()` and `localhostAllowedOrigins()`.
pub const LOCALHOST: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

/// The hostname of a Host header, or the reason it is refused.
pub fn validate_host(header: Option<&str>, allowed: &[String]) -> Result<String, String> {
    let Some(header) = header.filter(|h| !h.is_empty()) else {
        return Err("Missing Host header".into());
    };
    let hostname = Url::parse(&format!("http://{header}")).ok().and_then(|u| u.host_str().map(String::from));
    let Some(hostname) = hostname else {
        return Err(format!("Invalid Host header: {header}"));
    };
    if allowed.contains(&hostname) { Ok(hostname) } else { Err(format!("Invalid Host: {hostname}")) }
}

/// An absent or empty Origin passes; anything else must be a URL whose hostname is allowed.
pub fn validate_origin(header: Option<&str>, allowed: &[String]) -> Result<(), String> {
    let Some(header) = header.filter(|h| !h.is_empty()) else {
        return Ok(());
    };
    let invalid = || format!("Invalid Origin header: {header}");
    let url = Url::parse(header).map_err(|_| invalid())?;
    let hostname = url.host_str().filter(|h| !h.is_empty()).ok_or_else(invalid)?;
    let scheme = format!("{}:", url.scheme());
    let scheme_wildcard = scheme != "http:" && scheme != "https:" && allowed.contains(&format!("{scheme}//*"));
    if scheme_wildcard || allowed.iter().any(|a| a == hostname) { Ok(()) } else { Err(format!("Invalid Origin: {hostname}")) }
}

pub fn allowed_list(extra: &[String]) -> Vec<String> {
    LOCALHOST.iter().map(|s| s.to_string()).chain(extra.iter().cloned()).collect()
}

fn digest(value: &str) -> [u8; 32] {
    Sha256::digest(value.as_bytes()).into()
}

/// Constant-time bearer check; hashing first keeps the token length out of the timing. No token leaves the server open.
pub fn authorized(authorization: Option<&str>, token: Option<&str>) -> bool {
    let Some(token) = token.filter(|t| !t.is_empty()) else {
        return true;
    };
    let (got, want) = (digest(authorization.unwrap_or("")), digest(&format!("Bearer {token}")));
    got.iter().zip(want.iter()).fold(0u8, |acc, (a, b)| acc | (a ^ b)) == 0
}

pub fn is_loopback(host: &str) -> bool {
    host == "localhost" || host == "::1" || host == "[::1]" || host.starts_with("127.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bearer_check() {
        assert!(authorized(None, None));
        assert!(authorized(None, Some("")));
        assert!(authorized(Some("Bearer s"), Some("s")));
        assert!(!authorized(Some("Bearer t"), Some("s")));
        assert!(!authorized(None, Some("s")));
        assert!(!authorized(Some("bearer s"), Some("s")));
    }

    #[test]
    fn loopback_hosts() {
        assert!(is_loopback("127.0.0.2") && is_loopback("localhost") && is_loopback("[::1]") && is_loopback("::1"));
        assert!(!is_loopback("0.0.0.0") && !is_loopback("example.org"));
    }
}
