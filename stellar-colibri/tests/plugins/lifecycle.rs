use super::*;
use futures::poll;
use std::sync::Arc;
use stellar_colibri::Result;
use tokio::sync::Notify;

struct Reject;
#[async_trait]
impl TransactionPlugin for Reject {
    fn id(&self) -> &str {
        "reject"
    }
    async fn input(&self, _: TransactionInput, _: &PipelineContext) -> Result<TransactionInput> {
        Err(BTX_012.failure())
    }
}
struct FailAfter;
#[async_trait]
impl TransactionPlugin for FailAfter {
    fn id(&self) -> &str {
        "fail-after"
    }
    async fn after_send(&self, _: Submission, _: &PipelineContext) -> Result<Submission> {
        Err(GEN_000.error("output"))
    }
}
struct Pause(Arc<Notify>);
#[async_trait]
impl TransactionPlugin for Pause {
    fn id(&self) -> &str {
        "pause"
    }
    async fn after_send(&self, result: Submission, _: &PipelineContext) -> Result<Submission> {
        self.0.notified().await;
        Ok(result)
    }
}
struct BadFinalizer;
#[async_trait]
impl TransactionPlugin for BadFinalizer {
    fn id(&self) -> &str {
        "bad-finalizer"
    }
    async fn finally(&self, _: &PipelineContext) -> Result<()> {
        Err(GEN_000.error("cleanup"))
    }
}
fn plugin() -> ChannelAccountsPlugin {
    ChannelAccountsPlugin::new([channel(3)])
}

#[tokio::test]
async fn held_until_output_hook_failure() {
    let ch = plugin();
    let gate = Arc::new(Notify::new());
    let p = success_rpc()
        .client()
        .classic_pipeline()
        .with_plugin(ch.clone())
        .with_plugin(Pause(gate.clone()))
        .with_plugin(FailAfter);
    let mut result = Box::pin(p.run(input()));
    assert!(poll!(&mut result).is_pending());
    assert_eq!(ch.pool.stats().active, 1);
    gate.notify_one();
    assert_eq!(result.await.unwrap_err().message, "output");
    assert_eq!(ch.pool.stats().active, 0);
}

#[tokio::test]
async fn later_input_failure() {
    let ch = plugin();
    let p = client()
        .classic_pipeline()
        .with_plugin(ch.clone())
        .with_plugin(Reject);
    assert!(p.run(input()).await.unwrap_err().is(BTX_012));
    assert_eq!(ch.pool.stats().active, 0)
}

#[tokio::test]
async fn earlier_output_failure() {
    let ch = plugin();
    let p = success_rpc()
        .client()
        .classic_pipeline()
        .with_plugin(FailAfter)
        .with_plugin(ch.clone());
    assert_eq!(p.run(input()).await.unwrap_err().message, "output");
    assert_eq!(ch.pool.stats().active, 0)
}

#[tokio::test]
async fn failing_cleanup() {
    let ch = plugin();
    let p = client()
        .classic_pipeline()
        .with_plugin(BadFinalizer)
        .with_plugin(ch.clone())
        .with_plugin(Reject);
    let err = p.run_with(&p.context(), input()).await.unwrap_err();
    assert!(!err.cleanup.is_empty());
    assert_eq!(ch.pool.stats().active, 0)
}

#[tokio::test]
async fn early_input_error() {
    let ch = plugin();
    let p = client()
        .classic_pipeline()
        .with_plugin(Reject)
        .with_plugin(ch.clone());
    assert!(p.run(input()).await.unwrap_err().is(BTX_012));
    assert_eq!(ch.pool.stats().active, 0)
}

#[tokio::test]
async fn missing_provider_releases_lease() {
    let ch = ChannelAccountsPlugin::new([NativeAccount::new(key(3).public_key())]);
    let p = client().classic_pipeline().with_plugin(ch.clone());
    assert!(p.run(input()).await.unwrap_err().is(ACC_NAT_004));
    assert_eq!(ch.pool.stats().active, 0)
}

#[tokio::test]
async fn holds_through_slow_hook() {
    let ch = plugin();
    let gate = Arc::new(Notify::new());
    let p = success_rpc()
        .client()
        .classic_pipeline()
        .with_plugin(ch.clone())
        .with_plugin(Pause(gate.clone()));
    let mut run = Box::pin(p.run(input()));
    assert!(poll!(&mut run).is_pending());
    let mut next = Box::pin(ch.pool.acquire(81111));
    assert!(poll!(&mut next).is_pending());
    gate.notify_one();
    run.await.unwrap();
    let next = next.await.unwrap();
    assert_eq!(next.channel().address(), channel(3).address())
}

#[tokio::test]
async fn wakes_next_after_error() {
    let ch = plugin();
    let first = ch.pool.acquire(70000).await.unwrap();
    let p = client()
        .classic_pipeline()
        .with_plugin(ch.clone())
        .with_plugin(Reject);
    let mut run = Box::pin(p.run(input()));
    assert!(poll!(&mut run).is_pending());
    let mut queued = Box::pin(ch.pool.acquire(82222));
    assert!(poll!(&mut queued).is_pending());
    drop(first);
    assert!(run.await.unwrap_err().is(BTX_012));
    assert_eq!(queued.await.unwrap().run_id(), 82222);
}

#[tokio::test]
async fn classic_success() {
    let ch = plugin();
    let rpc = success_rpc();
    let p = rpc.client().classic_pipeline().with_plugin(ch.clone());
    p.run(input()).await.unwrap();
    let sent = wire::from_base64(rpc.params(1)["transaction"].as_str().unwrap()).unwrap();
    assert_eq!(tx::source(&sent), key(3).public_key().into());
    assert_eq!(tx::operations(&sent), input().operations);
    assert_eq!(signer::signatures(&sent).len(), 2);
    assert_eq!(ch.pool.stats().active, 0);
}

#[tokio::test]
async fn failed_build_releases() {
    let ch = plugin();
    let rpc = Rpc::new([batch([])]);
    let p = rpc.client().classic_pipeline().with_plugin(ch.clone());
    assert!(p.run(input()).await.is_err());
    assert_eq!(ch.pool.stats().active, 0)
}

#[tokio::test]
async fn cancellation_with_retained_trace() {
    let ch = plugin();
    let p = success_rpc()
        .client()
        .classic_pipeline()
        .with_plugin(ch.clone())
        .with_plugin(Pause(Arc::new(Notify::new())));
    let ctx = p.context();
    let mut run = Box::pin(p.run_with(&ctx, input()));
    assert!(poll!(&mut run).is_pending());
    assert_eq!(ch.pool.stats().active, 1);
    drop(run);
    assert_eq!(ch.pool.stats().active, 0);
    assert!(run_resources(&ctx).is_empty());
}

#[tokio::test]
async fn finalization_without_a_lease_leaves_other_runs_alone() {
    let ch = plugin();
    let pipeline = client().classic_pipeline();
    let ctx = pipeline.context();
    let lease = ch.pool.acquire(ctx.run_id() + 1).await.unwrap();
    ch.finally(&ctx).await.unwrap();
    assert_eq!(ch.pool.stats().active, 1);
    assert_eq!(
        ch.pool.allocation(lease.run_id()).unwrap().address(),
        lease.channel().address()
    );
    drop(lease);
    assert_eq!(ch.pool.stats().active, 0);
}
fn invocation() -> TransactionInput {
    cfg().operation(op(OperationBody::InvokeHostFunction(Default::default())))
}

fn invocation_rpc() -> Rpc {
    let data = SorobanTransactionData {
        resource_fee: 500,
        ..Default::default()
    };
    let result = wire::base64(&ScVal::U32(50)).unwrap();
    let tx = invocation().builder().build().unwrap();
    Rpc::new([
        batch([account(key(3).public_key(), 99)]),
        json!({"latestLedger":301,"transactionData":wire::base64(&data).unwrap(),"minResourceFee":"500","results":[{"xdr":result,"auth":[]}]}),
        json!({"sequence":305}),
        pending(),
        support::submitted(&tx, ScVal::U32(51)),
    ])
}

#[tokio::test]
async fn invoke_later_input_failure() {
    let channels = plugin();
    let c = invocation_rpc().client();
    let rejected = c
        .invoke_pipeline()
        .with_plugin(channels.clone())
        .with_plugin(Reject);
    assert!(rejected.run(invocation()).await.unwrap_err().is(BTX_012));
    assert_eq!(channels.pool.stats().active, 0);
    let ok = c.invoke_pipeline().with_plugin(channels.clone());
    assert_eq!(
        ok.run(invocation()).await.unwrap().return_value,
        Some(ScVal::U32(51))
    );
    assert_eq!(channels.pool.stats().active, 0);
}

#[tokio::test]
async fn invoke_earlier_output_failure() {
    let channels = plugin();
    let p = invocation_rpc()
        .client()
        .invoke_pipeline()
        .with_plugin(FailAfter)
        .with_plugin(channels.clone());
    assert_eq!(p.run(invocation()).await.unwrap_err().message, "output");
    assert_eq!(channels.pool.stats().active, 0);
    assert_eq!(
        channels
            .pool
            .acquire(5100)
            .await
            .unwrap()
            .channel()
            .address(),
        channel(3).address()
    );
}

#[tokio::test]
async fn invoke_failing_cleanup() {
    let channels = plugin();
    let p = client()
        .invoke_pipeline()
        .with_plugin(BadFinalizer)
        .with_plugin(channels.clone())
        .with_plugin(Reject);
    let error = p.run_with(&p.context(), invocation()).await.unwrap_err();
    assert!(!error.cleanup.is_empty());
    assert_eq!(channels.pool.stats().active, 0);
    assert_eq!(
        channels
            .pool
            .acquire(5200)
            .await
            .unwrap()
            .channel()
            .address(),
        channel(3).address()
    );
}

#[tokio::test]
async fn invoke_early_input_error() {
    let channels = plugin();
    let p = client()
        .invoke_pipeline()
        .with_plugin(Reject)
        .with_plugin(channels.clone());
    assert!(p.run(invocation()).await.unwrap_err().is(BTX_012));
    assert_eq!(channels.pool.stats().active, 0);
    assert_eq!(
        channels
            .pool
            .acquire(5300)
            .await
            .unwrap()
            .channel()
            .address(),
        channel(3).address()
    );
}

#[tokio::test]
async fn invoke_missing_provider_releases_lease() {
    let channels = ChannelAccountsPlugin::new([NativeAccount::new(key(3).public_key())]);
    let p = client().invoke_pipeline().with_plugin(channels.clone());
    assert!(p.run(invocation()).await.unwrap_err().is(ACC_NAT_004));
    assert_eq!(channels.pool.stats().active, 0);
    assert_eq!(
        channels
            .pool
            .acquire(5400)
            .await
            .unwrap()
            .channel()
            .address(),
        channel(3).address()
    );
}

#[tokio::test]
async fn invoke_holds_through_slow_hook() {
    let channels = plugin();
    let gate = Arc::new(Notify::new());
    let p = invocation_rpc()
        .client()
        .invoke_pipeline()
        .with_plugin(channels.clone())
        .with_plugin(Pause(gate.clone()));
    let mut run = Box::pin(p.run(invocation()));
    assert!(poll!(&mut run).is_pending());
    assert_eq!(channels.pool.stats().active, 1);
    let mut next = Box::pin(channels.pool.acquire(5500));
    assert!(poll!(&mut next).is_pending());
    gate.notify_one();
    run.await.unwrap();
    let next = next.await.unwrap();
    assert_eq!(next.channel().address(), channel(3).address());
}

#[tokio::test]
async fn invoke_wakes_next_after_error() {
    let channels = plugin();
    let first = channels.pool.acquire(5600).await.unwrap();
    let p = client()
        .invoke_pipeline()
        .with_plugin(channels.clone())
        .with_plugin(Reject);
    let mut run = Box::pin(p.run(invocation()));
    assert!(poll!(&mut run).is_pending());
    let next = invocation_rpc()
        .client()
        .invoke_pipeline()
        .with_plugin(channels.clone());
    let mut queued = Box::pin(next.run(invocation()));
    assert!(poll!(&mut queued).is_pending());
    assert_eq!(channels.pool.stats().waiting, 2);
    drop(first);
    assert!(run.await.unwrap_err().is(BTX_012));
    queued.await.unwrap();
    assert_eq!(channels.pool.stats().active, 0);
    assert_eq!(channels.pool.stats().waiting, 0);
}
