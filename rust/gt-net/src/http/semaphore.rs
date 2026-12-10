//! `src/services/http/semaphore.ts`: the global cap on concurrent outbound requests and the per-host
//! bulkhead under it. Waiters are served in order, and a cancelled call drops out of the line.

use crate::call_signal::CallSignal;
use crate::constants::max_concurrent_fetches;
use crate::error::FetchError;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use tokio::sync::oneshot;

#[derive(Default)]
struct State {
    active: usize,
    queue: VecDeque<(u64, oneshot::Sender<()>)>,
    next_id: u64,
}

/// A place in the line; leaving it (the caller was cancelled) gives back a slot that was granted meanwhile.
struct Waiter {
    sem: Arc<FetchSemaphore>,
    id: u64,
    receiver: oneshot::Receiver<()>,
    settled: bool,
}

impl Waiter {
    /// Leaves the line; true when a slot had already been granted (it is then kept, not returned).
    fn settle(&mut self) -> bool {
        self.settled = true;
        self.receiver.close();
        if self.receiver.try_recv().is_ok() {
            return true;
        }
        self.sem
            .lock()
            .queue
            .retain(|(queued, _)| *queued != self.id);
        false
    }
}

impl Drop for Waiter {
    fn drop(&mut self) {
        if !self.settled && self.settle() {
            self.sem.release();
        }
    }
}

pub struct FetchSemaphore {
    max: usize,
    state: Mutex<State>,
}

/// One slot; dropping it frees the slot and wakes the next waiter.
pub struct Permit(Arc<FetchSemaphore>);

impl Drop for Permit {
    fn drop(&mut self) {
        self.0.release();
    }
}

impl FetchSemaphore {
    pub fn new(max: usize) -> Arc<Self> {
        Arc::new(FetchSemaphore {
            max,
            state: Mutex::new(State::default()),
        })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// `acquire(signal)`: an aborted `signal` rejects with its reason, also while queued.
    pub async fn acquire(
        self: &Arc<Self>,
        signal: Option<&CallSignal>,
    ) -> Result<Permit, FetchError> {
        if let Some(reason) = signal.and_then(CallSignal::reason) {
            return Err(FetchError::aborted(&reason));
        }
        let mut waiter = {
            let mut state = self.lock();
            if state.active < self.max {
                state.active += 1;
                return Ok(Permit(Arc::clone(self)));
            }
            let (sender, receiver) = oneshot::channel();
            state.next_id += 1;
            let id = state.next_id;
            state.queue.push_back((id, sender));
            Waiter {
                sem: Arc::clone(self),
                id,
                receiver,
                settled: false,
            }
        };
        let aborted = match signal {
            Some(signal) => tokio::select! {
                _ = &mut waiter.receiver => None,
                reason = signal.aborted() => Some(reason),
            },
            None => {
                let _ = (&mut waiter.receiver).await;
                None
            }
        };
        match aborted {
            None => {
                waiter.settled = true;
                Ok(Permit(Arc::clone(self)))
            }
            Some(reason) => {
                // A grant that landed at the same moment stands: the caller holds the slot.
                if waiter.settle() {
                    Ok(Permit(Arc::clone(self)))
                } else {
                    Err(FetchError::aborted(&reason))
                }
            }
        }
    }

    fn release(&self) {
        let mut state = self.lock();
        state.active = state.active.saturating_sub(1);
        while let Some((_, sender)) = state.queue.pop_front() {
            state.active += 1;
            if sender.send(()).is_ok() {
                return;
            }
            state.active -= 1;
        }
    }

    pub fn pending(&self) -> usize {
        self.lock().queue.len()
    }

    pub fn running(&self) -> usize {
        self.lock().active
    }
}

static GLOBAL: LazyLock<Arc<FetchSemaphore>> =
    LazyLock::new(|| FetchSemaphore::new(max_concurrent_fetches() as usize));

/// `fetchSemaphore`.
pub fn fetch_semaphore() -> &'static Arc<FetchSemaphore> {
    &GLOBAL
}

/// `PER_HOST_LIMIT`: no host may hold more than a third of the global budget.
fn per_host_limit() -> usize {
    ((max_concurrent_fetches() / 3.0).floor() as usize).max(2)
}

static HOSTS: LazyLock<Mutex<HashMap<String, Arc<FetchSemaphore>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// `hostSemaphore(url)`: the bulkhead of the URL's host, `None` for a URL that does not parse.
pub fn host_semaphore(url: &str) -> Option<Arc<FetchSemaphore>> {
    let host = url::Url::parse(url)
        .ok()?
        .host_str()
        .unwrap_or("")
        .to_string();
    let mut hosts = HOSTS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(existing) = hosts.get(&host) {
        return Some(Arc::clone(existing));
    }
    if hosts.len() >= 500 {
        hosts.retain(|_, sem| sem.running() != 0 || sem.pending() != 0);
    }
    let sem = FetchSemaphore::new(per_host_limit());
    hosts.insert(host, Arc::clone(&sem));
    Some(sem)
}
