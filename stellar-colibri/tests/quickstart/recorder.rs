use super::*;
use stellar_colibri_testkit::recorder::*;
fn trace() -> stellar_colibri::Result<TestObserver> {
    let options = RecorderOptions {
        capture: CaptureLevel::Trace,
        events: Detail::Full,
        profiling: ProfilingOptions {
            timings: true,
            fees: true,
            resources: true,
        },
        authorization: AuthorizationOptions {
            level: Detail::Full,
            signatures: false,
        },
        ..Default::default()
    };
    Ok(TestRecorder::from_env(options)?.observer(file!()))
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn captures_decoded_sac_read() -> TestResult {
    let c = client();
    let mut token = native(&c).await?;
    let o = trace()?;
    o.attach(&mut token, &ObservationOptions::named("XLM"));
    let n = o
        .test(
            "captures_decoded_sac_read",
            o.capture("decimals", token.decimals()),
        )
        .await?;
    assert_eq!(n, 7);
    let rows = o.report().records;
    assert_eq!(rows[1].data.as_ref().unwrap()["result"], 7);
    assert_eq!(
        rows[2].execution.as_ref().unwrap().kind,
        ExecutionKind::Read
    );
    assert_eq!(rows[2].call_id.as_ref(), Some(&rows[1].id));
    assert_eq!(rows[2].test_id.as_ref(), Some(&rows[0].id));
    assert!(o.report().diagnostics.is_empty());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn records_signed_sac_transfer() -> TestResult {
    let c = client();
    let mut token = native(&c).await?;
    let src = funded(&c).await?;
    let dst = funded(&c).await?;
    let before = token.balance(&dst.address()).await?;
    let o = trace()?;
    o.attach(&mut token, &ObservationOptions::named("XLM"));
    let result = o
        .test(
            "records_signed_sac_transfer",
            token.transfer(&src.address(), &dst.address(), 7, signed(&src)),
        )
        .await?;
    let report = o.report();
    let exec = report.records[1].execution.as_ref().unwrap();
    assert_eq!(exec.hash.as_ref(), Some(&result.hash));
    assert_eq!(exec.method.as_deref(), Some("transfer"));
    assert_eq!(exec.kind, ExecutionKind::Invoke);
    assert_eq!(exec.chain, ChainStatus::ConfirmedSuccess);
    assert!(exec.fee_charged.is_some());
    assert!(exec.simulations[0].instructions.unwrap() > 0);
    assert!(exec.events.as_ref().unwrap().contract_count >= 1);
    assert_eq!(token.balance(&dst.address()).await?, before + 7);
    assert!(report.diagnostics.is_empty());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn records_classic_fee_bump_hashes() -> TestResult {
    let c = client();
    let src = funded(&c).await?;
    let payer = funded(&c).await?;
    let mut asset = c
        .native_xlm()
        .with_plugin(stellar_colibri::plugins::FeeBumpPlugin::signed_by(
            &payer, 200,
        ));
    let o = trace()?;
    o.attach(&mut asset, &ObservationOptions::named("Classic XLM"));
    let result = o
        .test(
            "records_classic_fee_bump_hashes",
            asset.transfer(payer.public_key(), "1", signed(&src)),
        )
        .await?;
    let report = o.report();
    let exec = report.records[1].execution.as_ref().unwrap();
    assert_eq!(exec.hash.as_ref(), Some(&result.submission.hash));
    assert!(exec.inner_hash.is_some());
    assert_ne!(exec.hash, exec.inner_hash);
    assert_eq!(exec.chain, ChainStatus::ConfirmedSuccess);
    assert_eq!(exec.kind, ExecutionKind::Classic);
    assert_eq!(exec.operations, ["payment"]);
    assert!(report.diagnostics.is_empty());
    Ok(())
}
