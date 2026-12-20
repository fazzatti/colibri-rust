//! Lease decisions made while holding the pool lock. A run owns at most
//! one slot even when multiple steps concurrently acquire the same run.
use core::num::NonZeroUsize;

#[derive(Debug, PartialEq, Eq)]
pub enum Admission {
    Share(NonZeroUsize),
    Queue,
    Full,
}
pub fn admit(existing: Option<NonZeroUsize>, pending: usize, capacity: usize) -> Admission {
    match existing {
        Some(n) => n.checked_add(1).map_or(Admission::Full, Admission::Share),
        None if pending >= capacity => Admission::Full,
        None => Admission::Queue,
    }
}

/// Take this many distinct accounts and the same length FIFO prefix.
pub fn dispatch(active: usize, limit: usize, available: usize, waiting: usize) -> usize {
    limit.saturating_sub(active).min(available).min(waiting)
}

#[derive(Debug, PartialEq, Eq)]
pub enum Release {
    Retain(NonZeroUsize),
    Return,
    Cancel,
}
pub fn release(references: NonZeroUsize, assigned: bool) -> Release {
    match NonZeroUsize::new(references.get() - 1) {
        Some(left) => Release::Retain(left),
        None if assigned => Release::Return,
        None => Release::Cancel,
    }
}
