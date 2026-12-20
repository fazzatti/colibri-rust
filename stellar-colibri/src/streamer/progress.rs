//! Ledger delivery decisions shared by the live and archive drivers.
#[derive(Debug, PartialEq, Eq)]
pub enum Delivery {
    Regressed,
    Stopped,
    Unchanged,
    Completed,
}
pub fn delivery(start: u32, next: u32, stopped: bool) -> Delivery {
    if next < start {
        Delivery::Regressed
    } else if stopped {
        Delivery::Stopped
    } else if next == start {
        Delivery::Unchanged
    } else {
        Delivery::Completed
    }
}
pub fn progressing(start: u32, next: u32, running: bool) -> bool {
    next > start || (next == start && !running)
}
/// The archive ends just before the first live ledger, bounded by the
/// inclusive caller limit. Called only while strictly behind the boundary.
pub fn archive_stop(oldest: u32, stop: Option<u32>) -> u32 {
    (oldest - 1).min(stop.unwrap_or(u32::MAX))
}
/// A checkpoint failure is terminal, even when a data error is skippable.
/// Avoid invoking the user's recovery handler on the checkpoint path.
pub fn allows_skip(checkpoint_failure: bool, decision: impl FnOnce() -> bool) -> bool {
    !checkpoint_failure && decision()
}
