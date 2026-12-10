//! The stdio connection of `serveStdio` (SDK 2.x): era negotiation on the opening exchange, one pinned
//! instance, the pump's reply ordering. Pure: it consumes bytes and returns lines, logs and pending work.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use futures::FutureExt;
use gt_net::call_signal::CallSignal;
use gt_net::config::LogLevel;
use gt_net::logger::LogEntry;
use serde_json::Value;

use crate::core::{Body, Era, Prepared, Reply, Server};
use crate::host::{BoxFut, Host};
use crate::jsonrpc::{INTERNAL_ERROR, RpcError, error_line, success_line};
use crate::message::{Msg, Parsed, parse_line};

mod negotiate;
mod phases;

pub use negotiate::listen_reply;

pub const MAX_BUFFER: usize = 10 * 1024 * 1024;

enum Phase {
    Opening,
    Probe(Server),
    Pinned(Era, Server),
    Closed,
}

pub struct Pending {
    pub id: Value,
    pub fut: BoxFut<'static, Reply>,
    pub cancelled: Arc<AtomicBool>,
}

#[derive(Default)]
pub struct Step {
    /// (virtual time, arrival order, line)
    pub ready: Vec<(u32, usize, String, Value)>,
    pub pending: Vec<Pending>,
    pub logs: Vec<LogEntry>,
    pub close: bool,
}

struct Flight {
    signal: CallSignal,
    cancelled: Arc<AtomicBool>,
}

pub struct Engine {
    host: Arc<dyn Host>,
    phase: Phase,
    buf: Vec<u8>,
    clock: u32,
    seq: usize,
    flights: HashMap<String, Flight>,
}

pub(super) fn transport_error(text: String) -> LogEntry {
    LogEntry::new(LogLevel::Error, "MCP stdio transport error").field("error", text)
}

pub fn reply_line(id: &Value, reply: Reply) -> String {
    match reply {
        Reply::Ok(v) => success_line(id, v),
        Reply::Err(e) => error_line(id, &e),
    }
}

impl Engine {
    pub fn new(host: Arc<dyn Host>) -> Self {
        Engine { host, phase: Phase::Opening, buf: Vec::new(), clock: 0, seq: 0, flights: HashMap::new() }
    }

    fn server(&self) -> Server {
        Server::new(self.host.clone())
    }

    fn ready(&mut self, step: &mut Step, time: u32, id: &Value, line: String) {
        self.seq += 1;
        step.ready.push((time, self.seq, line, id.clone()));
    }

    fn answer(&mut self, step: &mut Step, id: &Value, at: u32, prepared: Prepared, signal: CallSignal) {
        match prepared.body {
            Body::Now(reply) => self.ready(step, at + prepared.cost, id, reply_line(id, reply)),
            Body::Later(mut fut) => {
                if let Some(reply) = (&mut fut).now_or_never() {
                    return self.ready(step, at + prepared.cost, id, reply_line(id, reply));
                }
                let cancelled = Arc::new(AtomicBool::new(false));
                self.flights.insert(id.to_string(), Flight { signal, cancelled: cancelled.clone() });
                step.pending.push(Pending { id: id.clone(), fut, cancelled });
            }
        }
    }

    fn cancel(&mut self, step: &mut Step, params: Option<&Value>) {
        let Some(id) = params.and_then(|p| p.get("requestId")) else {
            return;
        };
        if let Some(f) = self.flights.remove(&id.to_string()) {
            f.cancelled.store(true, Ordering::SeqCst);
            f.signal.abort_with(gt_net::error::AbortReason::default());
        }
        let now = self.clock;
        step.ready.retain(|(t, _, _, rid)| rid != id || *t <= now);
    }

    fn deliver(&mut self, era: Era, msg: Msg, step: &mut Step) {
        match msg {
            Msg::Request { id, method, params } => {
                let signal = CallSignal::new();
                let at = self.clock;
                let server = match &self.phase {
                    Phase::Probe(s) | Phase::Pinned(_, s) => s,
                    _ => return,
                };
                let prepared = server.prepare(era, &method, params.as_ref(), signal.clone());
                self.answer(step, &id, at, prepared, signal);
            }
            Msg::Notification { method, params } if method == "notifications/cancelled" => self.cancel(step, params.as_ref()),
            _ => {}
        }
        self.clock += 1;
    }

    fn process(&mut self, msg: Msg, step: &mut Step) {
        match &self.phase {
            Phase::Closed => {}
            Phase::Pinned(era, _) => {
                let era = *era;
                self.pinned(era, msg, step);
            }
            _ => self.opening(msg, step),
        }
    }

    /// One read from stdin.
    pub fn feed(&mut self, chunk: &[u8]) -> Step {
        let mut step = Step::default();
        self.clock = 0;
        if self.buf.len() + chunk.len() > MAX_BUFFER {
            self.buf.clear();
            step.logs.push(transport_error(format!("Error: ReadBuffer exceeded maximum size of {MAX_BUFFER} bytes")));
            step.close = true;
            return step;
        }
        self.buf.extend_from_slice(chunk);
        // One pass and one drain per read: draining per line made a chunk of many short lines quadratic.
        let buf = std::mem::take(&mut self.buf);
        let mut start = 0;
        while let Some(n) = buf[start..].iter().position(|b| *b == b'\n') {
            let line = &buf[start..start + n];
            start += n + 1;
            match parse_line(line) {
                Parsed::Skip => {}
                Parsed::Invalid => step.logs.push(transport_error("Error: invalid JSON-RPC message".into())),
                Parsed::Msg(m) => self.process(m, &mut step),
            }
        }
        self.buf = buf;
        self.buf.drain(..start);
        step.ready.sort_by_key(|(t, s, ..)| (*t, *s));
        step
    }

    pub fn internal_error(id: &Value) -> String {
        error_line(id, &RpcError::new(INTERNAL_ERROR, "Internal server error"))
    }
}
