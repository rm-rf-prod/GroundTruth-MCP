//! `src/services/telemetry-outcomes.ts`: a rolling window of the last 200 tool-invocation outcomes and the
//! counters derived from it.

use crate::jsfmt::round_to;
use indexmap::IndexMap;
use serde::Serialize;
use std::collections::VecDeque;
use std::sync::{Mutex, PoisonError};

const RECENT_OUTCOMES_CAP: usize = 200;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvocationOutcome {
    pub tool: String,
    pub request_id: String,
    pub ts: f64,
    pub duration_ms: f64,
    pub success: bool,
    pub cache_hit: bool,
    pub resolved: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolSummary {
    pub calls: usize,
    pub success_rate: f64,
    pub resolve_rate: f64,
    pub p50: f64,
    pub p95: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvocationSummary {
    pub total_calls: usize,
    pub success_rate: f64,
    pub resolve_rate: f64,
    pub error_rate: f64,
    pub by_tool: IndexMap<String, ToolSummary>,
}

/// The outcome window; the module functions use one process-wide instance.
#[derive(Debug, Default)]
pub struct Outcomes(VecDeque<InvocationOutcome>);

#[derive(Default)]
struct Tally {
    calls: usize,
    success: usize,
    resolved: usize,
    latencies: Vec<f64>,
}

/// `sorted[Math.floor(len * q)] ?? 0`.
fn at_quantile(sorted: &[f64], q: f64) -> f64 {
    sorted
        .get((sorted.len() as f64 * q).floor() as usize)
        .copied()
        .unwrap_or(0.0)
}

impl Outcomes {
    pub fn new() -> Self {
        Outcomes::default()
    }

    pub fn push(&mut self, outcome: InvocationOutcome) {
        self.0.push_back(outcome);
        if self.0.len() > RECENT_OUTCOMES_CAP {
            self.0.pop_front();
        }
    }

    pub fn recent(&self) -> Vec<InvocationOutcome> {
        self.0.iter().cloned().collect()
    }

    pub fn summary(&self) -> InvocationSummary {
        if self.0.is_empty() {
            return InvocationSummary {
                total_calls: 0,
                success_rate: 1.0,
                resolve_rate: 1.0,
                error_rate: 0.0,
                by_tool: IndexMap::new(),
            };
        }
        let mut tallies: IndexMap<&str, Tally> = IndexMap::new();
        let (mut success, mut resolved) = (0usize, 0usize);
        for o in &self.0 {
            success += usize::from(o.success);
            resolved += usize::from(o.resolved);
            let t = tallies.entry(o.tool.as_str()).or_default();
            t.calls += 1;
            t.success += usize::from(o.success);
            t.resolved += usize::from(o.resolved);
            t.latencies.push(o.duration_ms);
        }
        let by_tool = tallies
            .into_iter()
            .map(|(tool, mut t)| {
                t.latencies
                    .sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let calls = t.calls as f64;
                let summary = ToolSummary {
                    calls: t.calls,
                    success_rate: round_to(t.success as f64 / calls, 3),
                    resolve_rate: round_to(t.resolved as f64 / calls, 3),
                    p50: at_quantile(&t.latencies, 0.5),
                    p95: at_quantile(&t.latencies, 0.95),
                };
                (tool.to_string(), summary)
            })
            .collect();
        let total = self.0.len() as f64;
        InvocationSummary {
            total_calls: self.0.len(),
            success_rate: round_to(success as f64 / total, 3),
            resolve_rate: round_to(resolved as f64 / total, 3),
            error_rate: round_to(1.0 - success as f64 / total, 3),
            by_tool,
        }
    }

    pub fn reset(&mut self) {
        self.0.clear();
    }
}

fn window<R>(f: impl FnOnce(&mut Outcomes) -> R) -> R {
    static WINDOW: Mutex<Option<Outcomes>> = Mutex::new(None);
    f(WINDOW
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get_or_insert_with(Outcomes::new))
}

pub fn push_outcome(outcome: InvocationOutcome) {
    window(|w| w.push(outcome));
}

/// `getRecentOutcomes`: the last 200 outcomes, oldest first.
pub fn get_recent_outcomes() -> Vec<InvocationOutcome> {
    window(|w| w.recent())
}

pub fn get_invocation_summary() -> InvocationSummary {
    window(|w| w.summary())
}

/// `resetTelemetry`.
pub fn reset_telemetry() {
    window(Outcomes::reset);
}
