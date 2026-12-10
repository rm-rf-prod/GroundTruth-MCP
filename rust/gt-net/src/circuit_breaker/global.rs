//! The process-wide breaker table behind the module functions of `circuit-breaker.ts`.

use super::{Breakers, CircuitState, CircuitSummary};
use crate::clock::now_ms;
use crate::constants::{circuit_breaker_reset_ms, circuit_breaker_threshold};
use std::sync::{Mutex, PoisonError};

/// `extractDomain`: the WHATWG hostname of a URL, the input itself when it does not parse.
pub fn extract_domain(url: &str) -> String {
    match url::Url::parse(url) {
        Ok(parsed) => parsed.host_str().unwrap_or("").to_string(),
        Err(_) => url.to_string(),
    }
}

fn with<R>(f: impl FnOnce(&mut Breakers) -> R) -> R {
    static BREAKERS: Mutex<Option<Breakers>> = Mutex::new(None);
    let mut guard = BREAKERS.lock().unwrap_or_else(PoisonError::into_inner);
    let breakers = guard.get_or_insert_with(|| {
        Breakers::new(circuit_breaker_threshold(), circuit_breaker_reset_ms())
    });
    f(breakers)
}

pub fn is_circuit_open(domain: &str) -> bool {
    with(|b| b.is_open(domain, now_ms()))
}

pub fn record_success(domain: &str) {
    with(|b| b.record_success(domain, now_ms()));
}

pub fn record_failure(domain: &str) {
    with(|b| b.record_failure(domain, now_ms()));
}

pub fn get_circuit_state(domain: &str) -> CircuitState {
    with(|b| b.state(domain))
}

pub fn reset_circuit(domain: &str) {
    with(|b| b.reset(domain));
}

pub fn reset_all_circuits() {
    with(Breakers::reset_all);
}

pub fn get_circuit_summary() -> CircuitSummary {
    with(|b| b.summary(now_ms()))
}
