use super::*;
use std::sync::{Mutex, MutexGuard};

/// Clone a handle when stopping a stream from a consumer or another task.
/// A stopped run stays exclusive until its callbacks and checkpoints settle.
#[derive(Default, Clone)]
pub struct StreamHandle(Arc<Mutex<Progress>>);
#[derive(Default)]
struct Progress {
    active: Option<CancellationToken>,
    next: Option<u32>,
}
impl StreamHandle {
    fn lock(&self) -> MutexGuard<'_, Progress> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
    /// Whether a run is active and has yet to receive cancellation.
    pub fn is_running(&self) -> bool {
        self.lock()
            .active
            .as_ref()
            .is_some_and(|t| !t.is_cancelled())
    }
    /// Inspect the first unconsumed ledger known to this handle.
    pub fn next_ledger(&self) -> Option<u32> {
        self.lock().next
    }
    /// Cancel the current run without cancelling the caller’s parent token.
    pub fn stop(&self) {
        let signal = self.lock().active.clone();
        if let Some(signal) = signal {
            signal.cancel()
        }
    }
    pub(super) fn begin(&self, options: &StartOptions) -> Result<Run> {
        let mut state = self.lock();
        if state.active.is_some() {
            return Err(RPC_008.failure());
        }
        let signal = options.signal.child_token();
        state.active = Some(signal.clone());
        state.next = None;
        Ok(Run {
            handle: self.clone(),
            signal,
        })
    }
}
pub(super) struct Run {
    handle: StreamHandle,
    pub signal: CancellationToken,
}
impl Run {
    pub fn running(&self) -> bool {
        !self.signal.is_cancelled()
    }
    pub fn resume(&self, ledger: u32) {
        self.handle.lock().next = Some(ledger)
    }
    pub fn position(&self, start: u32) -> u32 {
        self.handle.next_ledger().unwrap_or(start)
    }
    pub async fn wait(&self, delay: Duration) {
        wait_for_stream(delay, &self.signal).await
    }
}
impl Drop for Run {
    fn drop(&mut self) {
        self.signal.cancel();
        self.handle.lock().active = None
    }
}
/// Wake immediately on stop, including when cancellation preceded the wait.
pub async fn wait_for_stream(delay: Duration, signal: &CancellationToken) {
    tokio::select! {biased;()=signal.cancelled()=>{},()=tokio::time::sleep(delay)=>{}}
}
