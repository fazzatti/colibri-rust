use serde_json::json;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use stellar_colibri::{
    ColibriError,
    memoize::{Memoize, MemoizePolicy as Policy},
};
use tokio::{
    task::yield_now,
    time::{Duration, Instant, advance, sleep},
};

const TTL: Duration = Duration::from_secs(1);
fn active() -> Policy {
    Policy {
        evict_on_expiry: true,
        ..Policy::expires_after(TTL)
    }
}
fn sticky() -> Policy {
    Policy {
        cache_rejected: true,
        ..Default::default()
    }
}
async fn tick(delta: Duration) {
    advance(delta).await;
    yield_now().await;
}

#[tokio::test(start_paused = true)]
async fn caches_getter() {
    let c = Memoize::default();
    assert_eq!(c.get((), || async { Ok(1) }).await.unwrap(), 1);
    assert_eq!(c.get((), || async { Ok(2) }).await.unwrap(), 1);
}

#[tokio::test(start_paused = true)]
async fn separate_getters() {
    let a = Memoize::default();
    let b = Memoize::default();
    a.get((), || async { Ok(1) }).await.unwrap();
    assert_eq!(b.get((), || async { Ok(2) }).await.unwrap(), 2);
}

#[tokio::test(start_paused = true)]
async fn getter_expiry() {
    let c = Memoize::new(Policy::expires_after(TTL));
    c.get((), || async { Ok(1) }).await.unwrap();
    tick(2 * TTL).await;
    assert_eq!(c.get((), || async { Ok(2) }).await.unwrap(), 2);
}

#[tokio::test(start_paused = true)]
async fn disabled_getter() {
    let c = Memoize::new(Policy::disabled());
    c.get((), || async { Ok(7) }).await.unwrap();
    assert!(c.is_empty().await);
}

#[tokio::test(start_paused = true)]
async fn getter_runtime_enabled() {
    let c = Memoize::new(Policy::disabled());
    c.get_with((), Policy::default(), || async { Ok(1) })
        .await
        .unwrap();
    assert_eq!(
        c.get_with((), Policy::default(), || async { Ok(2) })
            .await
            .unwrap(),
        1
    );
}

#[tokio::test(start_paused = true)]
async fn disabling_clears_getter() {
    let c = Memoize::default();
    c.get((), || async { Ok(1) }).await.unwrap();
    assert_eq!(
        c.get_with((), Policy::disabled(), || async { Ok(2) })
            .await
            .unwrap(),
        2
    );
    assert_eq!(c.get((), || async { Ok(3) }).await.unwrap(), 3);
}

#[tokio::test(start_paused = true)]
async fn missing_policy_uses_getter_defaults() {
    let c = Memoize::default();
    let optional: Option<Policy> = Default::default();
    c.get_with((), optional.unwrap_or_default(), || async { Ok(8) })
        .await
        .unwrap();
    assert_eq!(c.get((), || async { Ok(7) }).await.unwrap(), 8);
}

#[tokio::test(start_paused = true)]
async fn failed_getter_is_evicted() {
    let c = Memoize::default();
    assert!(
        c.get((), || async { Err(ColibriError::unexpected()) })
            .await
            .is_err()
    );
    assert_eq!(c.get((), || async { Ok(2) }).await.unwrap(), 2);
}

#[tokio::test(start_paused = true)]
async fn getter_caches_selected_failures() {
    let c = Memoize::new(sticky());
    assert!(
        c.get((), || async { Err(ColibriError::unexpected()) })
            .await
            .is_err()
    );
    assert!(c.get((), || async { Ok(2) }).await.is_err());
}

#[tokio::test(start_paused = true)]
async fn caches_method_arguments() {
    let c = Memoize::default();
    c.get((1, 2), || async { Ok(3) }).await.unwrap();
    c.get((1, 3), || async { Ok(4) }).await.unwrap();
    assert_eq!(c.len().await, 2);
    assert_eq!(c.get((1, 2), || async { Ok(0) }).await.unwrap(), 3);
}

#[tokio::test(start_paused = true)]
async fn independent_methods() {
    let a = Memoize::default();
    let b = Memoize::default();
    a.get("id", || async { Ok(1) }).await.unwrap();
    assert_eq!(b.get("id", || async { Ok(2) }).await.unwrap(), 2);
}

#[tokio::test(start_paused = true)]
async fn method_ttl() {
    let c = Memoize::new(Policy::expires_after(TTL));
    c.get(1, || async { Ok(1) }).await.unwrap();
    tick(TTL).await;
    assert_eq!(c.get(1, || async { Ok(2) }).await.unwrap(), 1);
    tick(Duration::from_millis(1)).await;
    assert_eq!(c.get(1, || async { Ok(3) }).await.unwrap(), 3);
}

#[tokio::test(start_paused = true)]
async fn disabled_method() {
    let c = Memoize::new(Policy::disabled());
    c.get(42, || async { Ok(1) }).await.unwrap();
    assert_eq!(c.get(42, || async { Ok(2) }).await.unwrap(), 2);
}

#[tokio::test(start_paused = true)]
async fn method_uses_runtime_ttl() {
    let c = Memoize::default();
    c.get(1, || async { Ok(1) }).await.unwrap();
    tick(2 * TTL).await;
    assert_eq!(
        c.get_with(1, Policy::expires_after(TTL), || async { Ok(2) })
            .await
            .unwrap(),
        2
    );
}

#[tokio::test(start_paused = true)]
async fn disabling_removes_only_one_method_key() {
    let c = Memoize::default();
    c.get(1, || async { Ok(1) }).await.unwrap();
    c.get(2, || async { Ok(2) }).await.unwrap();
    c.get_with(1, Policy::disabled(), || async { Ok(3) })
        .await
        .unwrap();
    assert_eq!(c.len().await, 1);
    assert_eq!(c.get(2, || async { Ok(4) }).await.unwrap(), 2);
}

#[tokio::test(start_paused = true)]
async fn runtime_partial_policy_keeps_rejection_default() {
    let c = Memoize::default();
    let opts = Policy {
        ttl: Some(TTL),
        ..Default::default()
    };
    assert!(
        c.get_with(5, opts, || async { Err(ColibriError::unexpected()) })
            .await
            .is_err()
    );
    assert_eq!(c.get(5, || async { Ok(5) }).await.unwrap(), 5);
}

#[tokio::test(start_paused = true)]
async fn custom_method_key() {
    let c = Memoize::default();
    let key = |v: &str| v.to_ascii_uppercase();
    c.get(key("xlm"), || async { Ok(1) }).await.unwrap();
    assert_eq!(c.get(key("XLM"), || async { Ok(2) }).await.unwrap(), 1);
}

#[tokio::test(start_paused = true)]
async fn failed_method_is_evicted() {
    let c = Memoize::<_, i32>::default();
    assert!(
        c.get(1, || async { Err(ColibriError::unexpected()) })
            .await
            .is_err()
    );
    assert!(c.is_empty().await);
}

#[tokio::test(start_paused = true)]
async fn method_failure_cached_on_request() {
    let c = Memoize::new(sticky());
    assert!(
        c.get(4, || async { Err(ColibriError::unexpected()) })
            .await
            .is_err()
    );
    assert_eq!(
        c.get(4, || async { Ok(2) }).await.unwrap_err().code,
        "GEN_000"
    );
}

#[tokio::test(start_paused = true)]
async fn unit_method_key() {
    let c = Memoize::default();
    c.get((), || async { Ok("value") }).await.unwrap();
    assert_eq!(c.get((), || async { Ok("next") }).await.unwrap(), "value");
}

#[tokio::test(start_paused = true)]
async fn object_key() {
    #[derive(Clone, PartialEq, Eq, Hash)]
    struct Method {
        network: u32,
        id: u32,
    }
    let c = Memoize::default();
    c.get(Method { network: 1, id: 2 }, || async { Ok(1) })
        .await
        .unwrap();
    assert_eq!(
        c.get(Method { network: 2, id: 2 }, || async { Ok(2) })
            .await
            .unwrap(),
        2
    );
}

#[tokio::test(start_paused = true)]
async fn array_key() {
    let c = Memoize::default();
    c.get([1, 2], || async { Ok(1) }).await.unwrap();
    assert_eq!(c.get([1, 2], || async { Ok(2) }).await.unwrap(), 1);
}

#[tokio::test(start_paused = true)]
async fn caches_none() {
    let c = Memoize::default();
    c.get((), || async { Ok(None) }).await.unwrap();
    assert_eq!(c.get((), || async { Ok(Some(1)) }).await.unwrap(), None);
}

#[tokio::test(start_paused = true)]
async fn caches_json_null() {
    let c = Memoize::default();
    c.get((), || async { Ok(json!(null)) }).await.unwrap();
    assert_eq!(
        c.get((), || async { Ok(json!(1)) }).await.unwrap(),
        json!(null)
    );
}

#[tokio::test(start_paused = true)]
async fn caches_false() {
    let c = Memoize::default();
    c.get((), || async { Ok(false) }).await.unwrap();
    assert!(!c.get((), || async { Ok(true) }).await.unwrap());
}

#[tokio::test(start_paused = true)]
async fn unrelated_property_is_untouched() {
    let state = (42, Memoize::default());
    state.1.get((), || async { Ok(1) }).await.unwrap();
    assert_eq!(state.0, 42);
}

#[tokio::test(start_paused = true)]
async fn cloned_client_shares_instance_cache() {
    let c = Memoize::default();
    let derived = c.clone();
    c.get(1, || async { Ok(1) }).await.unwrap();
    assert_eq!(derived.get(1, || async { Ok(2) }).await.unwrap(), 1);
}

#[tokio::test(start_paused = true)]
async fn distinct_opaque_keys() {
    #[derive(Hash, PartialEq, Eq, Clone)]
    enum Key {
        First,
        Second,
    }
    let c = Memoize::default();
    c.get(Key::First, || async { Ok(1) }).await.unwrap();
    assert_eq!(c.get(Key::Second, || async { Ok(2) }).await.unwrap(), 2);
}

#[tokio::test(start_paused = true)]
async fn zero_ttl_always_expires() {
    let c = Memoize::new(Policy::expires_after(Duration::ZERO));
    c.get((), || async { Ok(1) }).await.unwrap();
    assert_eq!(c.get((), || async { Ok(2) }).await.unwrap(), 2);
}

#[tokio::test(start_paused = true)]
async fn independent_getter_slots() {
    let state = (Memoize::default(), Memoize::default());
    state.0.get((), || async { Ok(1) }).await.unwrap();
    assert_eq!(state.1.get((), || async { Ok(2) }).await.unwrap(), 2);
}

#[tokio::test(start_paused = true)]
async fn independent_method_slots() {
    let c = Memoize::default();
    c.get(("balance", 1), || async { Ok(1) }).await.unwrap();
    assert_eq!(c.get(("supply", 1), || async { Ok(2) }).await.unwrap(), 2);
}

#[test]
fn defaults_are_enabled() {
    assert!(Policy::default().enabled);
    assert!(!Policy::default().cache_rejected);
}

#[tokio::test(start_paused = true)]
async fn indefinite_default() {
    let c = Memoize::default();
    c.get(1, || async { Ok(1) }).await.unwrap();
    tick(86400 * TTL).await;
    assert_eq!(c.get(1, || async { Ok(2) }).await.unwrap(), 1);
}

#[tokio::test(start_paused = true)]
async fn json_argument_identity() {
    let c = Memoize::default();
    c.get(json!([{"id":1}]).to_string(), || async { Ok(3) })
        .await
        .unwrap();
    assert_eq!(
        c.get(r#"[{"id":1}]"#.to_string(), || async { Ok(5) })
            .await
            .unwrap(),
        3
    );
}

#[tokio::test(start_paused = true)]
async fn setter_explicitly_invalidates() {
    let c = Memoize::default();
    c.get((), || async { Ok(7) }).await.unwrap();
    assert!(c.invalidate(&()).await);
    assert_eq!(c.get((), || async { Ok(8) }).await.unwrap(), 8);
}

#[tokio::test(start_paused = true)]
async fn active_expiry_evicts() {
    let c = Memoize::new(active());
    c.get((), || async { Ok(1) }).await.unwrap();
    tick(2 * TTL).await;
    assert!(c.is_empty().await);
}

#[tokio::test(start_paused = true)]
async fn default_expiry_is_lazy() {
    let c = Memoize::new(Policy::expires_after(TTL));
    c.get((), || async { Ok(1) }).await.unwrap();
    tick(2 * TTL).await;
    assert_eq!(c.len().await, 1);
}

#[tokio::test(start_paused = true)]
async fn timer_cannot_remove_replacement() {
    let c = Memoize::new(active());
    c.get((), || async { Ok(1) }).await.unwrap();
    tick(TTL / 2).await;
    c.invalidate(&()).await;
    c.get((), || async { Ok(2) }).await.unwrap();
    tick(TTL / 2).await;
    assert_eq!(c.len().await, 1);
    tick(TTL).await;
    assert!(c.is_empty().await);
}

#[tokio::test(start_paused = true)]
async fn instance_timers_are_independent() {
    let a = Memoize::new(active());
    let b = Memoize::new(active());
    a.get(1, || async { Ok(1) }).await.unwrap();
    tick(TTL / 2).await;
    b.get(1, || async { Ok(2) }).await.unwrap();
    tick(TTL / 2).await;
    assert!(a.is_empty().await);
    assert_eq!(b.len().await, 1);
}

#[tokio::test(start_paused = true)]
async fn key_timers_are_independent() {
    let c = Memoize::new(active());
    c.get(1, || async { Ok(1) }).await.unwrap();
    tick(TTL / 2).await;
    c.get(2, || async { Ok(2) }).await.unwrap();
    tick(TTL / 2).await;
    assert!(!c.invalidate(&1).await);
    assert!(c.invalidate(&2).await);
}

#[tokio::test(start_paused = true)]
async fn refresh_one_key() {
    let c = Memoize::new(active());
    c.get(1, || async { Ok(1) }).await.unwrap();
    tick(TTL / 2).await;
    c.invalidate(&1).await;
    c.get(1, || async { Ok(2) }).await.unwrap();
    tick(TTL / 2).await;
    assert_eq!(c.get(1, || async { Ok(3) }).await.unwrap(), 2);
}

#[tokio::test(start_paused = true)]
async fn active_custom_key() {
    let c = Memoize::new(active());
    c.get("usd".to_uppercase(), || async { Ok(1) })
        .await
        .unwrap();
    tick(2 * TTL).await;
    assert!(!c.invalidate(&"USD".to_string()).await);
}

#[tokio::test(start_paused = true)]
async fn refreshed_method_uses_injected_clock() {
    let offset = Arc::new(AtomicUsize::new(0));
    let now = Instant::now();
    let c = Memoize::with_clock(active(), {
        let offset = offset.clone();
        move || now + TTL * (offset.load(Ordering::Relaxed) as u32)
    });
    c.get(9, || async { Ok(1) }).await.unwrap();
    offset.store(2, Ordering::Relaxed);
    assert_eq!(c.get(9, || async { Ok(2) }).await.unwrap(), 2);
}

#[tokio::test(start_paused = true)]
async fn active_zero_ttl() {
    let c = Memoize::new(Policy {
        ttl: Some(Duration::ZERO),
        ..active()
    });
    c.get(1, || async { Ok(1) }).await.unwrap();
    tick(Duration::from_millis(1)).await;
    assert!(c.is_empty().await);
}

#[tokio::test(start_paused = true)]
async fn rapid_repeated_refresh() {
    let c = Memoize::new(active());
    c.get(1, || async { Ok(1) }).await.unwrap();
    c.clear().await;
    c.get(1, || async { Ok(2) }).await.unwrap();
    c.clear().await;
    c.get(1, || async { Ok(3) }).await.unwrap();
    tick(TTL / 2).await;
    assert_eq!(c.get(1, || async { Ok(4) }).await.unwrap(), 3);
    tick(TTL).await;
    assert!(c.is_empty().await);
}

#[tokio::test(start_paused = true)]
async fn getter_expired_before_timer() {
    let c = Memoize::new(active());
    c.get((), || async { Ok(1) }).await.unwrap();
    tick(TTL / 2).await;
    let shorter = Policy {
        ttl: Some(TTL / 3),
        ..active()
    };
    assert_eq!(
        c.get_with((), shorter, || async { Ok(2) }).await.unwrap(),
        2
    );
    tick(TTL).await;
    assert!(c.is_empty().await);
}

#[tokio::test(start_paused = true)]
async fn coalesces_in_flight_requests() {
    let c = Memoize::default();
    let starts = AtomicUsize::new(0);
    let (a, b) = tokio::join!(
        c.get("key", || async {
            starts.fetch_add(1, Ordering::SeqCst);
            sleep(TTL).await;
            Ok(42)
        }),
        c.get("key", || async {
            starts.fetch_add(1, Ordering::SeqCst);
            Ok(0)
        })
    );
    assert_eq!(starts.load(Ordering::SeqCst), 1);
    assert_eq!(a.unwrap(), 42);
    assert_eq!(b.unwrap(), 42);
}

#[tokio::test(start_paused = true)]
async fn failed_old_initializer_preserves_new_value() {
    let c = Memoize::default();
    let (a, b) = tokio::join!(
        c.get(1, || async {
            sleep(TTL).await;
            Err(ColibriError::unexpected())
        }),
        async {
            c.invalidate(&1).await;
            c.get(1, || async { Ok(2) }).await
        }
    );
    assert!(a.is_err());
    assert_eq!(b.unwrap(), 2);
    assert_eq!(c.get(1, || async { Ok(3) }).await.unwrap(), 2);
}

#[tokio::test(start_paused = true)]
async fn cancelled_loader_does_not_strand_key() {
    let c = Memoize::default();
    let wait = c.get(1, std::future::pending);
    assert!(tokio::time::timeout(TTL, wait).await.is_err());
    assert_eq!(c.get(1, || async { Ok(3) }).await.unwrap(), 3);
}
#[tokio::test(start_paused = true)]
async fn a_single_loader_can_recover_after_policy_changes() {
    let cache = Memoize::default();
    let offline = std::cell::Cell::new(true);
    let load = || async {
        if offline.get() {
            Err(ColibriError::unexpected())
        } else {
            Ok(7)
        }
    };
    assert!(cache.get_with(1, sticky(), load).await.is_err());
    assert!(cache.get_with(1, Policy::disabled(), load).await.is_err());
    assert!(cache.get_with(1, Policy::default(), load).await.is_err());
    offline.set(false);
    assert_eq!(cache.get_with(1, Policy::default(), load).await.unwrap(), 7);
}
