//! Stdio transport of the MCP server: reads stdin in chunks, runs the engine, writes replies in the pump's order
//! and finished tool calls in completion order.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use futures::StreamExt;
use futures::stream::FuturesUnordered;
use gt_net::logger::LogEntry;
use serde_json::Value;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::core::Reply;
use crate::engine::{Engine, Pending, reply_line};
use crate::host::Host;

/// The original drops tool calls still running when stdin ends; a short grace lets a finished client read them.
pub const EOF_GRACE: Duration = Duration::from_secs(2);

type Done = (Value, Reply, bool);

async fn write_line<W: AsyncWrite + Unpin>(out: &mut W, line: &str) -> bool {
    let mut bytes = Vec::with_capacity(line.len() + 1);
    bytes.extend_from_slice(line.as_bytes());
    bytes.push(b'\n');
    out.write_all(&bytes).await.is_ok()
}

async fn watch(p: Pending) -> Done {
    let reply = p.fut.await;
    (p.id, reply, p.cancelled.load(Ordering::SeqCst))
}

async fn emit<W: AsyncWrite + Unpin>(out: &mut W, done: Done) -> bool {
    let (id, reply, cancelled) = done;
    cancelled || write_line(out, &reply_line(&id, reply)).await
}

/// Serve one stdio connection until the input ends. `log` receives every log entry the connection produces.
pub async fn serve<R, W>(host: Arc<dyn Host>, mut input: R, out: &mut W, log: &(dyn Fn(LogEntry) + Sync), grace: Duration)
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let mut engine = Engine::new(host);
    let mut pending = FuturesUnordered::new();
    let mut buf = vec![0u8; 65_536];
    let mut open = true;
    while open || !pending.is_empty() {
        if !open {
            let drained = tokio::time::timeout(grace, async {
                while let Some(done) = pending.next().await {
                    if !emit(out, done).await {
                        break;
                    }
                }
            });
            let _ = drained.await;
            break;
        }
        tokio::select! {
            read = input.read(&mut buf) => {
                let n = read.unwrap_or(0);
                if n == 0 {
                    open = false;
                    continue;
                }
                let step = engine.feed(&buf[..n]);
                for entry in step.logs {
                    log(entry);
                }
                for (_, _, line, _) in step.ready {
                    if !write_line(out, &line).await {
                        return;
                    }
                }
                let _ = out.flush().await;
                pending.extend(step.pending.into_iter().map(watch));
                if step.close {
                    open = false;
                    pending.clear();
                }
            }
            Some(done) = pending.next(), if !pending.is_empty() => {
                if !emit(out, done).await {
                    return;
                }
                let _ = out.flush().await;
            }
        }
    }
    let _ = out.flush().await;
}
