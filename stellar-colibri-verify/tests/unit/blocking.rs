use super::*;
#[tokio::test]
async fn worker_panic_retains_the_requested_error_family() {
    let e = blocking::<()>(BLDV_044, || panic!("aborted extractor"))
        .await
        .unwrap_err();
    assert!(e.is(BLDV_044));
}
#[tokio::test]
async fn worker_propagates_regular_results() {
    assert_eq!(blocking(BLDV_044, || Ok(42)).await.unwrap(), 42);
}
