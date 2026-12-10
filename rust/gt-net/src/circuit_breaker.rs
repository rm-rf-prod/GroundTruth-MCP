//! `src/services/circuit-breaker.ts`: a per-domain breaker. Reading a domain creates its entry, and past
//! 500 entries the one with the oldest activity is evicted.

use indexmap::IndexMap;

mod global;
pub use global::*;

const MAX_BREAKERS: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircuitState {
    Closed,
    Open,
    HalfOpen,
}

impl CircuitState {
    pub fn name(self) -> &'static str {
        match self {
            CircuitState::Closed => "closed",
            CircuitState::Open => "open",
            CircuitState::HalfOpen => "half-open",
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct BreakerEntry {
    state: CircuitState,
    failures: f64,
    last_failure: f64,
    last_success: f64,
    /// Single-flight guard: true while a half-open probe is in flight.
    probe_pending: bool,
}

const FRESH: BreakerEntry = BreakerEntry {
    state: CircuitState::Closed,
    failures: 0.0,
    last_failure: 0.0,
    last_success: 0.0,
    probe_pending: false,
};

/// `getCircuitSummary`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CircuitSummary {
    pub open: usize,
    pub half_open: usize,
    pub closed: usize,
}

/// The breaker table with its thresholds; the module functions use one process-wide instance.
#[derive(Debug)]
pub struct Breakers {
    map: IndexMap<String, BreakerEntry>,
    threshold: f64,
    reset_ms: f64,
}

impl Breakers {
    pub fn new(threshold: f64, reset_ms: f64) -> Self {
        Breakers {
            map: IndexMap::new(),
            threshold,
            reset_ms,
        }
    }

    fn entry(&mut self, domain: &str) -> &mut BreakerEntry {
        if !self.map.contains_key(domain) && self.map.len() >= MAX_BREAKERS {
            self.evict_oldest();
        }
        self.map.entry(domain.to_string()).or_insert(FRESH)
    }

    /// The first entry with the strictly lowest last activity; an empty key is never removed.
    fn evict_oldest(&mut self) {
        let mut oldest = (String::new(), f64::INFINITY);
        for (key, e) in &self.map {
            let activity = e.last_failure.max(e.last_success);
            if activity < oldest.1 {
                oldest = (key.clone(), activity);
            }
        }
        if !oldest.0.is_empty() {
            self.map.shift_remove(&oldest.0);
        }
    }

    /// `isCircuitOpen`: true when the caller must fail fast. The first caller after the reset window owns the probe.
    pub fn is_open(&mut self, domain: &str, now: f64) -> bool {
        let reset_ms = self.reset_ms;
        let entry = self.entry(domain);
        match entry.state {
            CircuitState::Closed => false,
            CircuitState::Open if now - entry.last_failure >= reset_ms => {
                entry.state = CircuitState::HalfOpen;
                entry.probe_pending = true;
                false
            }
            CircuitState::Open => true,
            CircuitState::HalfOpen => entry.probe_pending,
        }
    }

    pub fn record_success(&mut self, domain: &str, now: f64) {
        let entry = self.entry(domain);
        entry.failures = 0.0;
        entry.state = CircuitState::Closed;
        entry.probe_pending = false;
        entry.last_success = now;
        entry.last_failure = 0.0;
    }

    pub fn record_failure(&mut self, domain: &str, now: f64) {
        let threshold = self.threshold;
        let entry = self.entry(domain);
        if entry.state == CircuitState::HalfOpen {
            entry.state = CircuitState::Open;
            entry.last_failure = now;
            entry.probe_pending = false;
            return;
        }
        entry.failures += 1.0;
        entry.last_failure = now;
        if entry.failures >= threshold {
            entry.state = CircuitState::Open;
        }
    }

    pub fn state(&mut self, domain: &str) -> CircuitState {
        self.entry(domain).state
    }

    pub fn reset(&mut self, domain: &str) {
        self.map.shift_remove(domain);
    }

    pub fn reset_all(&mut self) {
        self.map.clear();
    }

    pub fn summary(&self, now: f64) -> CircuitSummary {
        let mut summary = CircuitSummary {
            open: 0,
            half_open: 0,
            closed: 0,
        };
        for entry in self.map.values() {
            match entry.state {
                CircuitState::Open if now - entry.last_failure >= self.reset_ms => {
                    summary.half_open += 1
                }
                CircuitState::Open => summary.open += 1,
                CircuitState::HalfOpen => summary.half_open += 1,
                CircuitState::Closed => summary.closed += 1,
            }
        }
        summary
    }
}
