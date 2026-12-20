use super::*;
use futures::poll;
fn pool(channels: Vec<NativeAccount>, concurrency: usize, pending: usize) -> ChannelPool {
    ChannelPool::with_limits(
        channels,
        ChannelLimits {
            concurrency: Some(concurrency),
            max_pending: Some(pending),
        },
    )
    .unwrap()
}

#[tokio::test]
async fn same_run_shares_pending_and_active() {
    let pool = pool(vec![], 1, 1);
    let mut a = Box::pin(pool.acquire(10));
    assert!(poll!(&mut a).is_pending());
    let mut b = Box::pin(pool.acquire(10));
    assert!(poll!(&mut b).is_pending());
    assert_eq!(pool.stats().waiting, 1);
    pool.register([channel(3)]);
    let a = a.await.unwrap();
    let b = b.await.unwrap();
    let c = pool.acquire(10).await.unwrap();
    assert_eq!(c.run_id(), 10);
    assert_eq!(a.channel().address(), b.channel().address());
    assert_eq!(b.channel().address(), c.channel().address());
    drop(a);
    drop(b);
    assert_eq!(pool.stats().active, 1);
    drop(c);
    assert_eq!(pool.stats().active, 0)
}

#[tokio::test]
async fn shared_cap_across_pipelines() {
    let p = ChannelAccountsPlugin::with_pool(pool(vec![channel(3), channel(4)], 1, 3));
    let c = client();
    let a = c.classic_pipeline().context();
    let b = c.invoke_pipeline().context();
    let first = p.input(input(), &a).await.unwrap();
    let mut second = Box::pin(p.input(input(), &b));
    assert!(poll!(&mut second).is_pending());
    assert_eq!(
        p.pool.stats(),
        ChannelStats {
            active: 1,
            waiting: 1,
            total: 2
        }
    );
    assert_eq!(first.config.source, channel(4).address().clone().into());
    assert_eq!(first.config.sequence, None);
    assert_eq!(
        first.operations[0].source_account,
        Some(user().public_key().into())
    );
    assert_eq!(
        first.config.signers.envelopes[0].signer_key(),
        user().signer_key()
    );
    run_resources(&a).clear();
    let next = second.await.unwrap();
    assert_eq!(next.config.source, first.config.source);
    assert_eq!(p.pool.stats().active, 1);
    run_resources(&b).clear();
    assert_eq!(p.pool.stats().active, 0)
}

#[tokio::test]
async fn rejects_overload_at_admission() {
    let p = ChannelAccountsPlugin::with_pool(pool(vec![channel(3)], 1, 2));
    let lease = p.pool.acquire(900001).await.unwrap();
    let mut waiting = Box::pin(p.pool.acquire(900002));
    assert!(poll!(&mut waiting).is_pending());
    let c = client();
    let result = c
        .classic_pipeline()
        .with_plugin(p.clone())
        .run(input())
        .await
        .unwrap_err();
    assert!(result.is(CNC_CAPACITY));
    let original = std::error::Error::source(&result)
        .unwrap()
        .downcast_ref::<stellar_colibri::convee::BatchError>()
        .unwrap();
    assert_eq!(original.code, "CNC_CAPACITY");
    drop(lease);
    let active = waiting.await.unwrap();
    assert_eq!(active.run_id(), 900002);
    drop(active);
    assert_eq!(p.pool.stats().active, 0);
}

#[tokio::test]
async fn pending_includes_unregistered() {
    let pool = pool(vec![], 2, 2);
    let mut a = Box::pin(pool.acquire(1));
    assert!(poll!(&mut a).is_pending());
    let mut b = Box::pin(pool.acquire(2));
    assert!(poll!(&mut b).is_pending());
    assert!(pool.acquire(3).await.err().unwrap().is(CNC_CAPACITY));
    pool.register([channel(3)]);
    let active = a.await.unwrap();
    assert_eq!(active.channel().address(), channel(3).address());
    assert!(poll!(&mut b).is_pending());
    drop(active);
    assert_eq!(b.await.unwrap().channel().address(), channel(3).address())
}

#[tokio::test]
async fn late_registration_respects_limits() {
    let pool = pool(vec![channel(1)], 2, 3);
    let a = pool.acquire(1).await.unwrap();
    let mut b = Box::pin(pool.acquire(2));
    assert!(poll!(&mut b).is_pending());
    pool.register([channel(2)]);
    let b = b.await.unwrap();
    assert_eq!(b.channel().address(), channel(2).address());
    pool.register([channel(3)]);
    let mut c = Box::pin(pool.acquire(3));
    assert!(poll!(&mut c).is_pending());
    drop(a);
    let c = c.await.unwrap();
    assert_ne!(b.channel().address(), c.channel().address());
    assert_eq!(pool.stats().active, 2)
}

#[tokio::test]
async fn fifo_without_explicit_cap() {
    let pool = ChannelPool::new([channel(1), channel(1)]);
    let a = pool.acquire(1).await.unwrap();
    let mut b = Box::pin(pool.acquire(2));
    assert!(poll!(&mut b).is_pending());
    let mut c = Box::pin(pool.acquire(3));
    assert!(poll!(&mut c).is_pending());
    pool.register([channel(1)]);
    assert_eq!(pool.stats().waiting, 2);
    assert_eq!(pool.channels().len(), 1);
    drop(a);
    assert!(poll!(&mut c).is_pending());
    let b = b.await.unwrap();
    assert_eq!(b.run_id(), 2);
    drop(b);
    assert_eq!(c.await.unwrap().run_id(), 3);
}

#[test]
fn zero_concurrency() {
    let error = ChannelPool::with_limits(
        [],
        ChannelLimits {
            concurrency: Some(0),
            max_pending: None,
        },
    )
    .err()
    .unwrap();
    assert!(error.is(CNC_CONFIG));
}

#[test]
fn zero_budget() {
    assert!(
        ChannelPool::with_limits(
            [],
            ChannelLimits {
                concurrency: None,
                max_pending: Some(0)
            }
        )
        .err()
        .unwrap()
        .is(CNC_CONFIG)
    )
}

#[test]
fn supported_targets() {
    let plugin = ChannelAccountsPlugin::new([]);
    assert_eq!(plugin.id(), "ChannelAccountsPlugin");
    assert!(plugin.targets(CLASSIC_TRANSACTION_PIPELINE_ID));
    assert!(plugin.targets(INVOKE_CONTRACT_PIPELINE_ID));
    assert!(!plugin.targets(READ_FROM_CONTRACT_PIPELINE_ID));
}

#[test]
fn register_after_creation() {
    let p = ChannelAccountsPlugin::new([]);
    assert_eq!(p.channels().len(), 0);
    p.register_channels([channel(1), channel(1), channel(2)]);
    assert_eq!(p.channels().len(), 2);
}

#[tokio::test]
async fn explicit_target() {
    let p = ChannelAccountsPlugin::new([channel(3)]).target(ChannelTarget::Classic);
    assert!(p.targets(CLASSIC_TRANSACTION_PIPELINE_ID));
    let ctx = client().invoke_pipeline().context();
    let original = p.input(input(), &ctx).await.unwrap();
    assert_eq!(original.config.source, cfg().source);
    assert_eq!(p.pool.stats().active, 0);
    assert!(
        p.target(ChannelTarget::Invoke)
            .targets(INVOKE_CONTRACT_PIPELINE_ID)
    )
}

#[tokio::test]
async fn deduplicates_and_reuses() {
    let pool = ChannelPool::new([channel(1), channel(1)]);
    let lease = pool.acquire(1).await.unwrap();
    pool.register([channel(1)]);
    let again = pool.acquire(1).await.unwrap();
    assert_eq!(lease.channel().address(), again.channel().address());
    assert_eq!(pool.channels().len(), 1);
    assert_eq!(pool.allocation(1).unwrap().address(), channel(1).address());
}

#[tokio::test]
async fn waits_for_release() {
    let p = ChannelPool::new([channel(1)]);
    let a = p.acquire(1).await.unwrap();
    let mut b = Box::pin(p.acquire(2));
    assert!(poll!(&mut b).is_pending());
    drop(a);
    assert_eq!(b.await.unwrap().run_id(), 2)
}

#[test]
fn unknown_run() {
    let e = ChannelPool::new([]).allocation(222).err().unwrap();
    assert!(e.is(PLG_CHA_003));
    assert_eq!(e.data().unwrap()["runId"], 222)
}

#[tokio::test]
async fn drop_waiter() {
    let pool = pool(vec![], 1, 1);
    let mut waiting = Box::pin(pool.acquire(5));
    assert!(poll!(&mut waiting).is_pending());
    drop(waiting);
    assert_eq!(pool.stats().waiting, 0);
    pool.register([channel(3)]);
    let lease = pool.acquire(6).await.unwrap();
    assert_eq!(lease.run_id(), 6)
}

#[tokio::test]
async fn cancelled_front_preserves_next() {
    let pool = pool(vec![], 1, 2);
    let mut waiting = Box::pin(pool.acquire(5));
    assert!(poll!(&mut waiting).is_pending());
    let mut next = Box::pin(pool.acquire(6));
    assert!(poll!(&mut next).is_pending());
    drop(waiting);
    pool.register([channel(3)]);
    let lease = next.await.unwrap();
    assert_eq!(lease.run_id(), 6)
}
#[test]
fn empty_with_limits() {
    let p = ChannelPool::with_limits(
        [],
        ChannelLimits {
            concurrency: Some(1),
            max_pending: Some(1),
        },
    )
    .unwrap();
    assert_eq!(p.stats().total, 0);
}

#[tokio::test]
async fn released_run_has_no_allocation() {
    let pool = ChannelPool::new([channel(3)]);
    let lease = pool.acquire(222).await.unwrap();
    assert_eq!(lease.run_id(), 222);
    drop(lease);
    let err = pool.allocation(222).err().unwrap();
    assert!(err.is(PLG_CHA_003));
    assert_eq!(pool.stats().active, 0);
    assert_eq!(pool.stats().total, 1);
}

#[cfg(target_pointer_width = "64")]
#[test]
fn unsafe_integer_concurrency() {
    let limits = ChannelLimits {
        concurrency: Some(9_007_199_254_740_992),
        max_pending: None,
    };
    let error = ChannelPool::with_limits([], limits).err().unwrap();
    assert!(error.is(CNC_CONFIG));
}

#[cfg(target_pointer_width = "64")]
#[test]
fn unsafe_integer_max_pending() {
    let limits = ChannelLimits {
        concurrency: None,
        max_pending: Some(9_007_199_254_740_992),
    };
    let error = ChannelPool::with_limits([], limits).err().unwrap();
    assert!(error.is(CNC_CONFIG));
}

#[cfg(target_pointer_width = "64")]
#[test]
fn largest_safe_limits() {
    let limits = ChannelLimits {
        concurrency: Some(9_007_199_254_740_991),
        max_pending: Some(9_007_199_254_740_991),
    };
    let pool = ChannelPool::with_limits([channel(3)], limits).unwrap();
    assert_eq!(pool.stats().total, 1);
}
