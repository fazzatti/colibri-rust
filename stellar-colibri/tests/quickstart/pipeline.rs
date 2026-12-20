use super::*;
use stellar_colibri::{
    Signers, Simulation, Submission,
    asset::TokenMethod,
    resources::{Adjustment::*, ResourceChange::*, TransactionResources},
    steps::SIMULATE_TRANSACTION_STEP_ID,
};

fn decimals(token: &StellarAssetContract) -> Operation {
    token
        .call(TokenMethod::Decimals, vec![])
        .unwrap()
        .operation()
}
fn checked_envelope(s: &Submission) -> &TransactionEnvelope {
    let tx = &s.response.envelope_xdr;
    assert!(tx::resource_fee(tx) > 0);
    assert!(tx::inclusion_fee(tx) >= 100);
    assert!(s.response.result_xdr.fee_charged > 0);
    assert!(s.response.result_xdr.fee_charged <= tx::total_fee(tx));
    tx
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn create_invoke() -> TestResult {
    let c = client();
    assert_eq!(c.invoke_pipeline().id(), "InvokeContractPipeline");
    assert_eq!(c.rpc().network().await?.passphrase, c.passphrase());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn invoke_decimals() -> TestResult {
    let c = client();
    let token = native(&c).await?;
    let user = funded(&c).await?;
    let result = c
        .invoke_pipeline()
        .run(TransactionConfig::signed_by(&user).operation(decimals(&token)))
        .await?;
    assert_eq!(result.return_value, Some(ScVal::U32(7)));
    assert_eq!(result.hash.len(), 64);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn string_fee() -> TestResult {
    let c = client();
    let token = native(&c).await?;
    let user = funded(&c).await?;
    let fee = TransactionFee::from_inputs(Some("101"), None)?;
    let s = c
        .invoke(
            TransactionConfig::signed_by(&user)
                .fee(fee)
                .operation(decimals(&token)),
        )
        .await?;
    assert_eq!(tx::inclusion_fee(checked_envelope(&s)), 101);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn base_fee() -> TestResult {
    let c = client();
    let token = native(&c).await?;
    let user = funded(&c).await?;
    let s = c
        .invoke(
            TransactionConfig::signed_by(&user)
                .fee(TransactionFee::Base(102))
                .operation(decimals(&token)),
        )
        .await?;
    assert_eq!(tx::inclusion_fee(checked_envelope(&s)), 102);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn inclusion_fee() -> TestResult {
    let c = client();
    let token = native(&c).await?;
    let user = funded(&c).await?;
    let s = c
        .invoke(
            TransactionConfig::signed_by(&user)
                .fee(TransactionFee::Inclusion(103))
                .operation(decimals(&token)),
        )
        .await?;
    assert_eq!(tx::inclusion_fee(checked_envelope(&s)), 103);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn maximum_fee() -> TestResult {
    let c = client();
    let token = native(&c).await?;
    let user = funded(&c).await?;
    let s = c
        .invoke(
            TransactionConfig::signed_by(&user)
                .fee(TransactionFee::Max(10_000_000))
                .operation(decimals(&token)),
        )
        .await?;
    assert_eq!(tx::total_fee(checked_envelope(&s)), 10_000_000);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn resource_padding() -> TestResult {
    let c = client();
    let token = native(&c).await?;
    let user = funded(&c).await?;
    let p = c.invoke_pipeline();
    let context = p.context();
    let padding = TransactionResources {
        instructions: Pad(Percent(10.0)),
        write_bytes: Pad(Amount(10)),
        resource_fee: Pad(Amount(100_000)),
        ..Default::default()
    };
    let s = p
        .run_with(
            &context,
            TransactionConfig::signed_by(&user)
                .resources(padding)
                .operation(decimals(&token)),
        )
        .await?;
    let record = context.get(SIMULATE_TRANSACTION_STEP_ID).unwrap();
    let simulated = &record.output::<Simulation>().unwrap().transaction_data;
    let tx = checked_envelope(&s);
    assert_eq!(tx::inclusion_fee(tx), 100);
    let TransactionEnvelope::Tx(v1) = tx else {
        panic!()
    };
    let TransactionExt::V1(submitted) = &v1.tx.ext else {
        panic!()
    };
    let original = &simulated.resources;
    assert_eq!(
        submitted.resources.instructions,
        original.instructions + original.instructions.div_ceil(10)
    );
    assert_eq!(submitted.resources.write_bytes, original.write_bytes + 10);
    assert_eq!(submitted.resource_fee, simulated.resource_fee + 100_000);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn separate_envelope_and_address_authorization() -> TestResult {
    let c = client();
    let token = native(&c).await?;
    let user = funded(&c).await?;
    let bob = funded(&c).await?;
    let alice = funded(&c).await?;
    let args = vec![
        ScVal::Address(bob.address()),
        ScVal::Address(alice.address()),
        ScVal::from(10_000_000i128),
    ];
    let op = token.call(TokenMethod::Transfer, args)?.operation();
    let config = TransactionConfig::new(user.public_key())
        .with_signers(Signers::from(user).with_keypair(bob.clone()));
    let before = token.balance(&bob.address()).await?;
    let result = c.invoke(config.operation(op)).await?;
    assert_eq!(result.return_value, Some(ScVal::Void));
    assert_eq!(token.balance(&bob.address()).await?, before - 10_000_000);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn create_read() -> TestResult {
    let c = client();
    assert_eq!(c.read_pipeline().id(), "ReadFromContractPipeline");
    assert_eq!(c.rpc().network().await?.passphrase, c.passphrase());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn read_decimals() -> TestResult {
    let c = client();
    let token = native(&c).await?;
    assert_eq!(
        c.read_pipeline().run(decimals(&token).into()).await?,
        ScVal::U32(7)
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn read_void() -> TestResult {
    let c = client();
    let token = native(&c).await?;
    let self_address = ScVal::Address(ScAddress::Contract(token.id().clone()));
    let args = vec![self_address.clone(), self_address, ScVal::from(0i128)];
    let result = c
        .read(token.call(TokenMethod::Transfer, args)?.operation())
        .await?;
    assert_eq!(result, ScVal::Void);
    Ok(())
}
