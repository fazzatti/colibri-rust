use super::{kernel::polling_delay, progress::*};
use core::time::Duration;

#[kani::proof]
fn only_completed_live_ledgers_checkpoint() {
    let (start, next, stopped) = kani::any();
    let result = delivery(start, next, stopped);
    assert!(
        (result == Delivery::Completed) == (next > start && !stopped),
        "checkpoints require forward progress and complete delivery"
    );
    assert!(
        (result == Delivery::Regressed) == (next < start),
        "no regressions allowed even at stop"
    );
    assert!(
        (result == Delivery::Stopped) == (next >= start && stopped),
        "terminal stop skips further checkpoints"
    );
    assert!(
        (result == Delivery::Unchanged) == (next == start && !stopped),
        "empty pages do not advance"
    );
}

#[kani::proof]
fn archive_does_not_stall_or_overlap_live() {
    let (start, boundary, end, running): (u32, u32, Option<u32>, bool) = kani::any();
    kani::assume(start < boundary && end.is_none_or(|last| last >= start));
    let last = archive_stop(boundary, end);
    assert!(
        last >= start && last < boundary,
        "archive stays strictly behind the live window"
    );
    assert!(
        end.is_none_or(|cap| last <= cap),
        "archive respects user stop ledger"
    );
    assert!(
        last + 1 == boundary || end == Some(last),
        "archive stops at the earliest boundary"
    );
    let resume: u32 = kani::any();
    let ok = progressing(start, resume, running);
    assert!(
        ok == (resume >= start && (!running || resume != start)),
        "running archives must advance"
    );
}

#[kani::proof]
fn checkpoint_failures_never_skip() {
    let failed: bool = kani::any();
    let recovery: bool = kani::any();
    let mut called = false;
    let may_skip = allows_skip(failed, || {
        called = true;
        recovery
    });
    assert!(
        called != failed,
        "checkpoint failure bypasses user recovery"
    );
    assert!(
        may_skip == (recovery && !failed),
        "only permitted data failures can advance"
    );
}

fn duration() -> Duration {
    let nanos: u32 = kani::any();
    kani::assume(nanos < 1_000_000_000);
    Duration::new(kani::any(), nanos)
}

#[kani::proof]
fn no_poll_later_than_the_deadline() {
    let timeout = duration();
    let elapsed = duration();
    let interval = duration();
    let decision = polling_delay(timeout, elapsed, interval);
    if timeout <= elapsed {
        assert!(decision.is_none(), "elapsed timeout terminates polling");
    } else {
        let delay = decision.expect("time remains");
        assert!(
            delay <= interval,
            "polling never exceeds the configured interval"
        );
        assert!(
            elapsed + delay <= timeout,
            "polling delay is bounded by remaining time"
        );
        assert!(
            elapsed + delay == timeout || delay == interval,
            "wait for the full interval or the deadline"
        );
    }
}
