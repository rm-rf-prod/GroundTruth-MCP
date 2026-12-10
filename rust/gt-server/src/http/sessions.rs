//! The 2025-era sessions of the stateful endpoint: one transport and server per session, idle ones swept.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::legacy::Legacy;
use super::request::McpRequest;
use super::response::McpReply;
use crate::host::Host;

/// A session unused for this long is closed; its client gets 404 and re-initializes.
pub const IDLE: Duration = Duration::from_secs(30 * 60);

struct Entry {
    legacy: Arc<Legacy>,
    last_seen: Instant,
}

pub struct Sessions {
    host: Arc<dyn Host>,
    idle: Duration,
    map: Mutex<HashMap<String, Entry>>,
}

impl Sessions {
    pub fn new(host: Arc<dyn Host>, idle: Duration) -> Self {
        Sessions { host, idle, map: Mutex::default() }
    }

    fn table(&self) -> MutexGuard<'_, HashMap<String, Entry>> {
        self.map.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn len(&self) -> usize {
        self.table().len()
    }

    /// Idle sessions go on the next request, not on a timer, like the original.
    fn sweep(&self, now: Instant) {
        self.table().retain(|_, e| {
            let keep = now.duration_since(e.last_seen) <= self.idle;
            if !keep {
                e.legacy.close();
            }
            keep
        });
    }

    pub fn serve(&self, req: &McpRequest, parsed: Option<Value>) -> McpReply {
        let now = Instant::now();
        self.sweep(now);
        if let Some(id) = req.headers.get("mcp-session-id") {
            let hit = self.table().get_mut(&id).map(|e| {
                e.last_seen = now;
                e.legacy.clone()
            });
            let Some(legacy) = hit else {
                return McpReply::plain_error(404, -32001, "Session not found");
            };
            let reply = legacy.handle(req, parsed);
            if legacy.is_closed() {
                self.table().remove(&id);
            }
            return reply;
        }
        let legacy = Legacy::new(self.host.clone(), true);
        let reply = legacy.handle(req, parsed);
        if let Some(id) = legacy.session_id() {
            self.table().insert(id, Entry { legacy, last_seen: now });
        }
        reply
    }

    pub fn close_all(&self) {
        for (_, e) in self.table().drain() {
            e.legacy.close();
        }
    }
}
