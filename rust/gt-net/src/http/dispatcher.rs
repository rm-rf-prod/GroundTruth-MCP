//! `src/services/http/dispatcher.ts`: the one HTTP client of the process. Its resolver drops every blocked
//! address (so the address that was checked is the address connected to), and it never follows redirects,
//! uses a proxy or decodes bodies by itself.

use crate::ssrf_policy::is_blocked_for_fetch;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use std::net::SocketAddr;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

/// undici's default connect timeout.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// `keepAliveTimeout`.
const KEEP_ALIVE: Duration = Duration::from_secs(60);
/// `headersTimeout`.
pub(crate) const HEADERS_TIMEOUT: Duration = Duration::from_secs(15);

type BoxError = Box<dyn std::error::Error + Send + Sync>;

struct GuardedResolver;

impl Resolve for GuardedResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_string();
        Box::pin(async move {
            let found: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), 0))
                .await
                .map_err(|e| -> BoxError { Box::new(e) })?
                .collect();
            let safe: Vec<SocketAddr> = found
                .into_iter()
                .filter(|a| !is_blocked_for_fetch(a.ip()))
                .collect();
            if safe.is_empty() {
                let message = format!("SSRF blocked: {host} resolves to private/blocked IP");
                return Err(BoxError::from(message));
            }
            Ok(Box::new(safe.into_iter()) as Addrs)
        })
    }
}

fn build() -> Result<reqwest::Client, String> {
    let roots = webpki_root_certs::TLS_SERVER_ROOT_CERTS
        .iter()
        .filter_map(|der| reqwest::Certificate::from_der(der.as_ref()).ok())
        .collect::<Vec<_>>();
    reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .dns_resolver(Arc::new(GuardedResolver))
        .connect_timeout(CONNECT_TIMEOUT)
        .pool_idle_timeout(KEEP_ALIVE)
        .pool_max_idle_per_host(50)
        .tls_certs_only(roots)
        .build()
        .map_err(|e| e.to_string())
}

static CLIENT: LazyLock<Result<reqwest::Client, String>> = LazyLock::new(build);

/// The shared client (building it is the only way this can fail).
pub fn client() -> Result<&'static reqwest::Client, crate::error::FetchError> {
    CLIENT.as_ref().map_err(|message| {
        crate::error::FetchError::error(format!("HTTP client unavailable: {message}"))
    })
}
