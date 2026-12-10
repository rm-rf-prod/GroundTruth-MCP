//! Answers a POST that carries requests as a server-sent event stream: replies in the pump's order, then in
//! completion order, a keepalive comment while calls run (SDK per-request stream of the 2025-era transport).

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use futures::FutureExt;
use futures::StreamExt;
use futures::stream::FuturesUnordered;
use gt_net::call_signal::CallSignal;
use gt_net::error::AbortReason;
use serde_json::Value;
use tokio::sync::mpsc;

use super::response::{KEEPALIVE, McpReply, frame};
use crate::core::{Body, Era, Server};
use crate::engine::reply_line;
use crate::message::Msg;

const KEEPALIVE_EVERY: Duration = Duration::from_secs(15);

struct Flight {
    signal: CallSignal,
    cancelled: Arc<AtomicBool>,
}

/// The calls of one server instance that are still running, so a cancellation can reach them.
#[derive(Clone, Default)]
pub struct Flights(Arc<Mutex<HashMap<String, Flight>>>);

impl Flights {
    fn table(&self) -> std::sync::MutexGuard<'_, HashMap<String, Flight>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn remove(&self, id: &Value) {
        self.table().remove(&id.to_string());
    }

    fn abort(&self, id: &Value) {
        if let Some(f) = self.table().remove(&id.to_string()) {
            f.signal.abort_with(AbortReason::default());
        }
    }

    /// `notifications/cancelled`: abort the call and keep its reply from being written.
    pub fn cancel(&self, params: Option<&Value>) -> Option<Value> {
        let id = params.and_then(|p| p.get("requestId"))?;
        if let Some(f) = self.table().remove(&id.to_string()) {
            f.cancelled.store(true, Ordering::SeqCst);
            f.signal.abort_with(AbortReason::default());
        }
        Some(id.clone())
    }
}

type Ready = (u32, usize, Value, String);

type Call = std::pin::Pin<Box<dyn std::future::Future<Output = (Value, crate::core::Reply, Arc<AtomicBool>)> + Send>>;

struct Plan {
    ready: Vec<Ready>,
    pending: FuturesUnordered<Call>,
    calls: Vec<Value>,
}

fn plan(server: &Server, flights: &Flights, messages: Vec<Msg>) -> Plan {
    let mut plan = Plan { ready: Vec::new(), pending: FuturesUnordered::new(), calls: Vec::new() };
    let (mut clock, mut seq) = (0u32, 0usize);
    for msg in messages {
        match msg {
            Msg::Request { id, method, params } => {
                let signal = CallSignal::new();
                let prepared = server.prepare(Era::Legacy, &method, params.as_ref(), signal.clone());
                seq += 1;
                let at = clock + prepared.cost;
                match prepared.body {
                    Body::Now(r) => plan.ready.push((at, seq, id.clone(), reply_line(&id, r))),
                    Body::Later(mut fut) => match (&mut fut).now_or_never() {
                        Some(r) => plan.ready.push((at, seq, id.clone(), reply_line(&id, r))),
                        None => {
                            let cancelled = Arc::new(AtomicBool::new(false));
                            flights.table().insert(id.to_string(), Flight { signal, cancelled: cancelled.clone() });
                            plan.calls.push(id.clone());
                            plan.pending.push(Box::pin(async move { (id, fut.await, cancelled) }));
                        }
                    },
                }
            }
            Msg::Notification { method, params } if method == "notifications/cancelled" => {
                if let Some(id) = flights.cancel(params.as_ref()) {
                    plan.ready.retain(|(t, _, rid, _)| *rid != id || *t <= clock);
                }
            }
            _ => {}
        }
        clock += 1;
    }
    plan.ready.sort_by_key(|(t, s, ..)| (*t, *s));
    plan
}

async fn drive(server: Arc<Server>, flights: Flights, messages: Vec<Msg>, tx: mpsc::Sender<Vec<u8>>) {
    let Plan { ready, mut pending, calls } = plan(&server, &flights, messages);
    let mut open = true;
    for (_, _, _, line) in ready {
        open = open && tx.send(frame(&line)).await.is_ok();
    }
    let mut hung = false;
    let mut tick = tokio::time::interval_at(tokio::time::Instant::now() + KEEPALIVE_EVERY, KEEPALIVE_EVERY);
    while !pending.is_empty() || hung {
        tokio::select! {
            Some((id, reply, cancelled)) = pending.next(), if !pending.is_empty() => {
                flights.remove(&id);
                if cancelled.load(Ordering::SeqCst) {
                    hung = true;
                } else {
                    open = open && tx.send(frame(&reply_line(&id, reply))).await.is_ok();
                }
            }
            _ = tick.tick(), if open => {
                open = tx.send(KEEPALIVE.to_vec()).await.is_ok();
            }
            () = tx.closed() => break,
            else => break,
        }
        if !open && pending.is_empty() {
            break;
        }
    }
    // The client may have left mid-call: abort what still runs, as the SDK does on res "close".
    for id in &calls {
        flights.abort(id);
    }
}

pub fn respond(server: Arc<Server>, flights: Flights, messages: Vec<Msg>, session: Option<&str>) -> McpReply {
    let (tx, rx) = mpsc::channel(32);
    tokio::spawn(drive(server, flights, messages, tx));
    McpReply::sse(rx, session)
}
