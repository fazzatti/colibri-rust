use super::*;
use std::time::Duration;

#[tokio::test(start_paused = true)]
async fn descriptive() {
    let rpc = Rpc::new([sim(strval("USD"))]);
    let token = rpc.client().asset(usd()).to_contract().unwrap();
    assert_eq!(token.symbol().await.unwrap(), "USD");
    assert_eq!(token.symbol().await.unwrap(), "USD");
    assert_eq!(rpc.called().len(), 1)
}

#[tokio::test(start_paused = true)]
async fn disabled() {
    let rpc = Rpc::new([sim(strval("first")), sim(strval("second"))]);
    let token = rpc
        .client()
        .asset(usd())
        .to_contract()
        .unwrap()
        .with_cache(MemoizePolicy::disabled());
    assert_eq!(token.name().await.unwrap(), "first");
    assert_eq!(token.name().await.unwrap(), "second");
}

#[tokio::test(start_paused = true)]
async fn expires() {
    let rpc = Rpc::new([sim(ScVal::U32(7)), sim(ScVal::U32(9))]);
    let token = rpc
        .client()
        .asset(usd())
        .to_contract()
        .unwrap()
        .with_cache(MemoizePolicy::expires_after(Duration::from_secs(3)));
    assert_eq!(token.decimals().await.unwrap(), 7);
    tokio::time::advance(Duration::from_secs(4)).await;
    assert_eq!(token.decimals().await.unwrap(), 9);
}

#[tokio::test(start_paused = true)]
async fn rejected_load() {
    let rpc = Rpc::new([json!({"error":"first"}), sim(strval("ok"))]);
    let token = rpc.client().asset(usd()).to_contract().unwrap();
    assert!(token.name().await.unwrap_err().is(SIM_001));
    assert_eq!(token.name().await.unwrap(), "ok");
}

#[tokio::test(start_paused = true)]
async fn cached_error() {
    let rpc = Rpc::new([json!({"error":"first"})]);
    let token = rpc
        .client()
        .asset(usd())
        .to_contract()
        .unwrap()
        .with_cache(MemoizePolicy {
            cache_rejected: true,
            ..Default::default()
        });
    assert!(token.symbol().await.unwrap_err().is(SIM_001));
    assert!(token.symbol().await.unwrap_err().is(SIM_001));
    assert_eq!(rpc.called().len(), 1);
}
