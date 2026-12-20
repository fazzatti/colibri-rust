use super::*;
use stellar_colibri::{http::STATUS, rpc::with_archive_read_retries};
use tokio::time::Instant;

#[tokio::test(start_paused = true)]
async fn transient_ledgers() {
    let m = Rpc::default();
    m.push(Err(STATUS.data(json!({"status":502}))));
    m.push(Err(STATUS.data(json!({"status":503}))));
    m.push(Ok(page(99)));
    let rpc = with_archive_read_retries(m.rpc());
    let t = Instant::now();
    let data = rpc
        .request("getLedgers", json!({"startLedger":99}))
        .await
        .unwrap();
    assert_eq!(data, page(99));
    assert_eq!(t.elapsed(), Duration::from_secs(3));
    assert_eq!(m.params(0), m.params(1));
    assert_eq!(m.params(1), m.params(2))
}

#[tokio::test(start_paused = true)]
async fn transient_events() {
    let m = Rpc::default();
    m.push(Err(STATUS.data(json!({"status":429}))));
    m.push(Err(STATUS.data(json!({"status":504}))));
    m.push(Ok(json!({"events":[]})));
    let rpc = with_archive_read_retries(m.rpc());
    let t = Instant::now();
    let data = rpc
        .request("getEvents", json!({"pagination":{"cursor":"here"}}))
        .await
        .unwrap();
    assert_eq!(data, json!({"events":[]}));
    assert_eq!(t.elapsed(), Duration::from_secs(3));
    assert_eq!(m.params(0), m.params(2))
}

#[tokio::test(start_paused = true)]
async fn server_error_not_classified_transient() {
    let m = Rpc::default();
    m.push(Err(STATUS.data(json!({"status":500}))));
    let rpc = with_archive_read_retries(m.rpc());
    let t = Instant::now();
    let e = rpc.request("getEvents", json!({})).await.unwrap_err();
    assert_eq!(e.data().unwrap()["status"], 500);
    assert!(t.elapsed().is_zero())
}

#[tokio::test(start_paused = true)]
async fn response_status_must_be_numeric() {
    let m = Rpc::default();
    m.push(Err(STATUS.data(json!({"status":"503"}))));
    let rpc = with_archive_read_retries(m.rpc());
    let e = rpc.request("getLedgers", json!({})).await.unwrap_err();
    assert!(e.is(STATUS));
    assert_eq!(m.called(), ["getLedgers"])
}

#[tokio::test(start_paused = true)]
async fn unrelated_error_preserved() {
    let m = Rpc::default();
    m.push(Err(RPC_006.data(json!({"status":503}))));
    let rpc = with_archive_read_retries(m.rpc());
    let e = rpc.request("getLedgers", json!({})).await.unwrap_err();
    assert!(e.is(RPC_006));
    assert_eq!(m.called(), ["getLedgers"])
}

#[tokio::test(start_paused = true)]
async fn preserves_final_failure() {
    let m = Rpc::default();
    m.push(Err(STATUS.data(json!({"status":502}))));
    m.push(Err(STATUS.data(json!({"status":503}))));
    m.push(Err(STATUS.data(json!({"status":504}))));
    let rpc = with_archive_read_retries(m.rpc());
    let t = Instant::now();
    let e = rpc.request("getLedgers", json!({})).await.unwrap_err();
    assert_eq!(e.data().unwrap()["status"], 504);
    assert_eq!(t.elapsed(), Duration::from_secs(3));
    assert_eq!(m.called().len(), 3)
}

#[tokio::test(start_paused = true)]
async fn never_retry_submission() {
    let m = Rpc::default();
    m.push(Err(STATUS.data(json!({"status":502}))));
    let rpc = with_archive_read_retries(m.rpc());
    assert!(
        rpc.request("sendTransaction", json!({}))
            .await
            .unwrap_err()
            .is(STATUS)
    );
    assert_eq!(m.called(), ["sendTransaction"])
}
