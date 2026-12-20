use super::*;

/// Simulate removal of a slot just as its timer wakes up.
#[tokio::test(start_paused = true)]
async fn late_expiry_tolerates_already_dropped_slot() {
    let cache = Memoize::<i32, i32>::default();
    cache.get(1, || async { Ok(7) }).await.unwrap();
    let slot = Arc::downgrade(cache.entries.lock().await.get(&1).unwrap());
    cache.clear().await;
    cache.get(1, || async { Ok(9) }).await.unwrap();
    expire(Arc::downgrade(&cache.entries), 1, slot, Instant::now()).await;
    assert_eq!(cache.get(1, || async { Ok(10) }).await.unwrap(), 9);
}
#[tokio::test(start_paused = true)]
async fn due_timer_evicts_current_slot() {
    let cache = Memoize::<i32, i32>::default();
    cache.get(1, || async { Ok(7) }).await.unwrap();
    let slot = Arc::downgrade(cache.entries.lock().await.get(&1).unwrap());
    expire(Arc::downgrade(&cache.entries), 1, slot, Instant::now()).await;
    assert!(cache.is_empty().await);
}
