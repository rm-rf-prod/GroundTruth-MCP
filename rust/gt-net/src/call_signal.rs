//! The tool call's abort signal (`runWithCallSignal`, `currentCallSignal`): an AbortSignal carried
//! by a tokio task-local, so fetch code that takes no signal parameter still honours the call.

use crate::error::AbortReason;
use std::future::Future;
use std::sync::{Arc, Mutex, PoisonError};
use tokio_util::sync::CancellationToken;

#[derive(Debug)]
struct Inner {
    token: CancellationToken,
    reason: Mutex<Option<AbortReason>>,
}

/// An abort signal: cheap to clone, aborts once, remembers the first reason.
#[derive(Debug, Clone)]
pub struct CallSignal(Arc<Inner>);

impl Default for CallSignal {
    fn default() -> Self {
        CallSignal(Arc::new(Inner {
            token: CancellationToken::new(),
            reason: Mutex::new(None),
        }))
    }
}

impl CallSignal {
    pub fn new() -> Self {
        CallSignal::default()
    }

    /// `controller.abort()`.
    pub fn abort(&self) {
        self.abort_with(AbortReason::default());
    }

    /// `controller.abort(reason)`: the first reason wins.
    pub fn abort_with(&self, reason: AbortReason) {
        let mut slot = self.0.reason.lock().unwrap_or_else(PoisonError::into_inner);
        if slot.is_none() {
            *slot = Some(reason);
        }
        drop(slot);
        self.0.token.cancel();
    }

    pub fn is_aborted(&self) -> bool {
        self.0.token.is_cancelled()
    }

    pub fn reason(&self) -> Option<AbortReason> {
        self.0
            .reason
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Resolves with the reason once aborted.
    pub async fn aborted(&self) -> AbortReason {
        self.0.token.cancelled().await;
        self.reason().unwrap_or_default()
    }

    /// `AbortSignal.any([a, b])`: aborts with the reason of whichever aborts first. Needs a runtime.
    pub fn any(signals: &[CallSignal]) -> CallSignal {
        let combined = CallSignal::new();
        if let Some(done) = signals.iter().find(|s| s.is_aborted()) {
            combined.abort_with(done.reason().unwrap_or_default());
            return combined;
        }
        for signal in signals {
            let (source, target) = (signal.clone(), combined.clone());
            tokio::spawn(async move {
                let reason = tokio::select! {
                    reason = source.aborted() => reason,
                    () = target.0.token.cancelled() => return,
                };
                target.abort_with(reason);
            });
        }
        combined
    }
}

tokio::task_local! {
    static CALL_SIGNAL: CallSignal;
}

/// Runs `fut` with `signal` as the call's signal.
pub async fn run_with_call_signal<F: Future>(signal: CallSignal, fut: F) -> F::Output {
    CALL_SIGNAL.scope(signal, fut).await
}

/// The signal of the call in progress, if any.
pub fn current_call_signal() -> Option<CallSignal> {
    CALL_SIGNAL.try_with(CallSignal::clone).ok()
}

/// Runs `fut` outside the current call's cancellation scope: shared or background work that must
/// outlive whichever call started it.
pub async fn detached<F: Future>(fut: F) -> F::Output {
    run_with_call_signal(CallSignal::new(), fut).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test]
    async fn the_signal_is_visible_inside_the_scope_only() {
        assert!(current_call_signal().is_none());
        let signal = CallSignal::new();
        let seen = run_with_call_signal(signal.clone(), async {
            current_call_signal().map(|s| s.is_aborted())
        })
        .await;
        assert_eq!(seen, Some(false));
        signal.abort();
        let seen = run_with_call_signal(signal, async {
            current_call_signal().map(|s| s.is_aborted())
        })
        .await;
        assert_eq!(seen, Some(true));
    }

    #[tokio::test]
    async fn detached_hides_an_aborted_signal() {
        let signal = CallSignal::new();
        signal.abort();
        let seen = run_with_call_signal(
            signal,
            detached(async { current_call_signal().map(|s| s.is_aborted()) }),
        )
        .await;
        assert_eq!(seen, Some(false));
    }

    #[tokio::test]
    async fn first_reason_wins_and_waiters_wake() {
        let signal = CallSignal::new();
        let waiter = tokio::spawn({
            let s = signal.clone();
            async move { s.aborted().await }
        });
        signal.abort_with(AbortReason::new("Error", "client cancelled"));
        signal.abort();
        let reason = waiter.await.unwrap();
        assert_eq!(
            (reason.name.as_str(), reason.message.as_str()),
            ("Error", "client cancelled")
        );
    }

    #[tokio::test]
    async fn any_follows_the_first_signal_to_abort() {
        let (a, b) = (CallSignal::new(), CallSignal::new());
        let both = CallSignal::any(&[a.clone(), b.clone()]);
        assert!(!both.is_aborted());
        b.abort_with(AbortReason::new("TimeoutError", "late"));
        tokio::time::timeout(Duration::from_secs(2), both.aborted())
            .await
            .unwrap();
        assert_eq!(both.reason().unwrap().name, "TimeoutError");
        let pre = CallSignal::new();
        pre.abort();
        assert!(CallSignal::any(&[pre, CallSignal::new()]).is_aborted());
    }
}
