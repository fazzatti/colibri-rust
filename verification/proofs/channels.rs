use super::leasing::*;
use core::num::NonZeroUsize;

#[kani::proof]
fn repeated_acquisition_shares_one_slot() {
    let n: usize = kani::any();
    kani::assume(n > 0);
    let previous = NonZeroUsize::new(n).unwrap();
    let result = admit(Some(previous), kani::any(), kani::any());
    if n == usize::MAX {
        assert!(result == Admission::Full, "reference count cannot wrap");
    } else {
        let Admission::Share(shared) = result else {
            panic!("duplicate run consumed another slot")
        };
        assert!(
            shared.get() == n + 1,
            "shared acquisition retains one extra owner"
        );
        assert!(
            release(shared, kani::any()) == Release::Retain(previous),
            "dropping one of two reservations keeps the slot"
        );
    }
}

#[kani::proof]
fn admission_bounds_pending_count() {
    let (pending, limit) = kani::any();
    let action = admit(None, pending, limit);
    if pending < limit {
        assert!(action == Admission::Queue, "new reservation added to FIFO");
        assert!(pending + 1 <= limit, "new run fits pending count");
    } else {
        assert!(action == Admission::Full, "full pool refuses a new run");
    }
}

#[kani::proof]
fn dispatch_respects_all_three_limits() {
    let (active, limit, available, waiting): (usize, usize, usize, usize) = kani::any();
    let n = dispatch(active, limit, available, waiting);
    assert!(
        n <= available && n <= waiting,
        "dispatch never exhausts either collection early"
    );
    if active >= limit {
        assert!(n == 0, "no capacity remains at the concurrency limit");
    } else {
        assert!(active + n <= limit, "dispatch preserves active limit");
        assert!(
            active + n == limit || n == available || n == waiting,
            "dispatch grants the longest available FIFO prefix"
        );
    }
}

#[kani::proof]
fn last_release_returns_or_cancels_exactly_once() {
    let n: usize = kani::any();
    kani::assume(n > 0);
    let assigned = kani::any();
    let action = release(NonZeroUsize::new(n).unwrap(), assigned);
    if n > 1 {
        assert!(
            action == Release::Retain(NonZeroUsize::new(n - 1).unwrap()),
            "live references prevent release"
        );
    } else if assigned {
        assert!(
            action == Release::Return,
            "last active lease returns account"
        );
    } else {
        assert!(
            action == Release::Cancel,
            "cancelled waiter returns no account"
        );
    }
}
