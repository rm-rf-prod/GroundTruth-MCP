//! `src/services/http/negative-cache.ts`: the retry policy, the 404 negative cache, the oversize cache and the
//! hosts that break markdown negotiation. All of it decides whether a URL is worth another round trip.

use indexmap::{IndexMap, IndexSet};
use std::sync::{Mutex, PoisonError};

/// Statuses worth a retry: rate limiting and the gateway errors a CDN emits mid-redeploy.
pub const RETRYABLE_STATUS: [u16; 5] = [429, 500, 502, 503, 504];

const NEGATIVE_TTL_MS: f64 = 120_000.0;
const NEGATIVE_CACHE_MAX: usize = 2000;
const OVERSIZE_TTL_MS: f64 = 24.0 * 60.0 * 60.0 * 1000.0;

pub fn is_retryable_status(status: u16) -> bool {
    RETRYABLE_STATUS.contains(&status)
}

/// `backoffDelayMs` with the random draw given: full-jitter exponential backoff.
pub fn backoff_delay_with(attempt: u32, base: f64, cap: f64, unit: f64) -> f64 {
    (unit * cap.min(base * 2f64.powi(attempt as i32))).floor()
}

/// `backoffDelayMs(attempt, base, cap)`.
pub fn backoff_delay_ms(attempt: u32, base: f64, cap: f64) -> f64 {
    let mut bytes = [0u8; 8];
    // A failing RNG leaves zeros: no jitter, still a valid delay.
    let _ = getrandom::fill(&mut bytes);
    let unit = (u64::from_le_bytes(bytes) >> 11) as f64 / (1u64 << 53) as f64;
    backoff_delay_with(attempt, base, cap, unit)
}

/// `host` of a URL (hostname and a non-default port), empty when it does not parse.
fn host_of(url: &str) -> String {
    let Ok(parsed) = url::Url::parse(url) else {
        return String::new();
    };
    let host = parsed.host_str().unwrap_or("");
    match parsed.port() {
        Some(port) => format!("{host}:{port}"),
        None => host.to_string(),
    }
}

/// The negative-cache state; the module functions use one process-wide instance.
#[derive(Debug, Default)]
pub struct Negatives {
    missing: IndexMap<String, f64>,
    oversize: IndexMap<String, f64>,
    broken_hosts: IndexSet<String>,
}

fn is_live(cache: &mut IndexMap<String, f64>, url: &str, now: f64) -> bool {
    match cache.get(url) {
        None => false,
        Some(until) if *until <= now => {
            cache.shift_remove(url);
            false
        }
        Some(_) => true,
    }
}

fn remember(cache: &mut IndexMap<String, f64>, url: &str, ttl_ms: f64, now: f64) {
    if cache.len() >= NEGATIVE_CACHE_MAX {
        cache.shift_remove_index(0);
    }
    cache.insert(url.to_string(), now + ttl_ms);
}

impl Negatives {
    pub fn new() -> Self {
        Negatives::default()
    }

    pub fn is_known_missing(&mut self, url: &str, now: f64) -> bool {
        is_live(&mut self.missing, url, now)
    }

    pub fn remember_missing(&mut self, url: &str, now: f64) {
        remember(&mut self.missing, url, NEGATIVE_TTL_MS, now);
    }

    pub fn is_oversize(&mut self, url: &str, now: f64) -> bool {
        is_live(&mut self.oversize, url, now)
    }

    pub fn remember_oversize(&mut self, url: &str, now: f64) {
        remember(&mut self.oversize, url, OVERSIZE_TTL_MS, now);
    }

    pub fn breaks_negotiation(&self, url: &str) -> bool {
        self.broken_hosts.contains(&host_of(url))
    }

    pub fn remember_broken_negotiation(&mut self, url: &str) {
        if self.broken_hosts.len() >= NEGATIVE_CACHE_MAX {
            self.broken_hosts.clear();
        }
        self.broken_hosts.insert(host_of(url));
    }

    pub fn clear(&mut self) {
        self.missing.clear();
        self.oversize.clear();
        self.broken_hosts.clear();
    }
}

fn state<R>(f: impl FnOnce(&mut Negatives) -> R) -> R {
    static STATE: Mutex<Option<Negatives>> = Mutex::new(None);
    f(STATE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get_or_insert_with(Negatives::new))
}

pub fn is_known_missing(url: &str) -> bool {
    state(|n| n.is_known_missing(url, crate::clock::now_ms()))
}

pub fn remember_missing(url: &str) {
    state(|n| n.remember_missing(url, crate::clock::now_ms()));
}

pub fn is_oversize(url: &str) -> bool {
    state(|n| n.is_oversize(url, crate::clock::now_ms()))
}

pub fn remember_oversize(url: &str) {
    state(|n| n.remember_oversize(url, crate::clock::now_ms()));
}

pub fn breaks_negotiation(url: &str) -> bool {
    state(|n| n.breaks_negotiation(url))
}

pub fn remember_broken_negotiation(url: &str) {
    state(|n| n.remember_broken_negotiation(url));
}

/// `clearNegativeCache`: the 404 and oversize caches and the negotiation verdicts.
pub fn clear_negative_cache() {
    state(Negatives::clear);
}
