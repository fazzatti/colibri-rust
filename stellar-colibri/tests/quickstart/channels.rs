use super::*;
use stellar_colibri::{
    NativeAccount, TransactionPlugin, asset::TokenMethod, plugins::*, signer::signatures,
    strkey::muxed_account,
};
fn set_domain(actor: &LocalSigner, name: &str) -> Operation {
    Operation {
        source_account: Some(actor.public_key().into()),
        body: OperationBody::SetOptions(SetOptionsOp {
            home_domain: Some(String32(name.try_into().unwrap())),
            ..Default::default()
        }),
    }
}
fn inner(envelope: &TransactionEnvelope) -> &Transaction {
    let TransactionEnvelope::TxFeeBump(bump) = envelope else {
        panic!()
    };
    &tx::inner(bump).tx
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn channel_and_sponsor() -> TestResult {
    let c = client();
    let payer = funded(&c).await?;
    let actor = funded(&c).await?;
    let sponsor = NativeAccount::from(payer.clone());
    let accounts = c.channel_accounts();
    let channels = accounts.open(&sponsor, 1, false, signed(&payer)).await?;
    let plugin = ChannelAccountsPlugin::new(channels.clone());
    let p = c
        .classic_pipeline()
        .with_plugin(plugin.clone())
        .with_plugin(FeeBumpPlugin::signed_by(&payer, 200));
    let result = p
        .run(signed(&actor).operation(set_domain(&actor, "channel-accounts.test")))
        .await?;
    let env = &result.submission.response.envelope_xdr;
    assert_eq!(tx::source(env), payer.public_key().into());
    assert_eq!(
        inner(env).source_account,
        channels[0].address().clone().into()
    );
    assert_eq!(
        inner(env).operations[0].source_account,
        Some(actor.public_key().into())
    );
    assert_eq!(plugin.pool.stats().active, 0);
    accounts.close(&sponsor, &channels, signed(&payer)).await?;
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn ten_parallel_submissions_then_reuse() -> TestResult {
    let c = client();
    let payer = funded(&c).await?;
    let actor = funded(&c).await?;
    let sponsor = NativeAccount::from(payer.clone());
    let accounts = c.channel_accounts();
    let channels = accounts.open(&sponsor, 10, false, signed(&payer)).await?;
    let plugin = ChannelAccountsPlugin::new(channels.clone());
    let p = c
        .classic_pipeline()
        .with_plugin(plugin.clone())
        .with_plugin(FeeBumpPlugin::signed_by(&payer, 200));
    let calls = (0..10).map(|index| {
        p.run(signed(&actor).operation(set_domain(&actor, &format!("p{index}.cha.test"))))
    });
    let results = futures::future::try_join_all(calls).await?;
    let sources = results
        .iter()
        .map(|r| {
            inner(&r.submission.response.envelope_xdr)
                .source_account
                .clone()
                .account_id()
        })
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        sources,
        channels
            .iter()
            .map(|account| account.address().clone())
            .collect()
    );
    let extra = p
        .run(signed(&actor).operation(set_domain(&actor, "continued.cha.test")))
        .await?;
    assert!(
        sources.contains(
            &inner(&extra.submission.response.envelope_xdr)
                .source_account
                .clone()
                .account_id()
        )
    );
    assert_eq!(
        plugin.pool.stats(),
        ChannelStats {
            active: 0,
            waiting: 0,
            total: 10
        }
    );
    accounts.close(&sponsor, &channels, signed(&payer)).await?;
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn real_builder_preserves_explicit_operation_sources() -> TestResult {
    let c = client();
    let channel = funded(&c).await?;
    let actor = funded(&c).await?;
    let plugin = ChannelAccountsPlugin::new([channel.clone().into()]);
    let p = c.classic_pipeline().with_plugin(plugin);
    let input = signed(&actor).operation(set_domain(&actor, "original.test"));
    let tx = p.run(input).await?.submission.response.envelope_xdr;
    assert_eq!(tx::source(&tx), channel.public_key().into());
    assert_eq!(
        tx::operations(&tx)[0].source_account,
        Some(actor.public_key().into())
    );
    assert_eq!(signatures(&tx).len(), 2);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn channel_invocation() -> TestResult {
    let c = client();
    let token = native(&c).await?;
    let payer = funded(&c).await?;
    let actor = funded(&c).await?;
    let sponsor = NativeAccount::from(payer.clone());
    let accounts = c.channel_accounts();
    let channels = accounts.open(&sponsor, 1, false, signed(&payer)).await?;
    let p = c
        .invoke_pipeline()
        .with_plugin(ChannelAccountsPlugin::new(channels.clone()))
        .with_plugin(FeeBumpPlugin::signed_by(&payer, 200));
    let op = token.call(TokenMethod::Decimals, vec![])?.operation();
    let result = p.run(signed(&actor).operation(op)).await?;
    assert_eq!(
        inner(&result.response.envelope_xdr).source_account,
        channels[0].address().clone().into()
    );
    assert_eq!(result.return_value, Some(ScVal::U32(7)));
    accounts.close(&sponsor, &channels, signed(&payer)).await?;
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn open_close() -> TestResult {
    let c = client();
    let payer = funded(&c).await?;
    let sponsor = NativeAccount::from(payer.clone());
    let accounts = c.channel_accounts();
    let channels = accounts.open(&sponsor, 2, false, signed(&payer)).await?;
    let read = c.ledger_entries();
    assert_eq!(channels.len(), 2);
    assert_eq!(read.account(channels[0].address()).await?.balance, 0);
    assert_eq!(read.account(channels[1].address()).await?.balance, 0);
    let receipts = accounts
        .close_with_concurrency(&sponsor, &channels, signed(&payer), 1)
        .await?;
    assert_eq!(receipts.len(), 1);
    assert_eq!(receipts[0].operations.len(), 2);
    assert!(read.get(channels[0].account_key()).await?.is_none());
    assert!(read.get(channels[1].account_key()).await?.is_none());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn close_by_sponsor_after_discarding_masters() -> TestResult {
    let c = client();
    let payer = funded(&c).await?;
    let sponsor = NativeAccount::from(payer.clone());
    let accounts = c.channel_accounts();
    let channels = accounts.open(&sponsor, 2, true, signed(&payer)).await?;
    let readonly = channels
        .iter()
        .map(|channel| NativeAccount::new(channel.address().clone()))
        .collect::<Vec<_>>();
    assert!(sponsor_can_sign(
        &c.ledger_entries()
            .account(readonly[0].address())
            .await?
            .value,
        sponsor.address()
    ));
    let result = accounts.close(&sponsor, &readonly, signed(&payer)).await?;
    assert_eq!(
        signatures(&result[0].submission.response.envelope_xdr).len(),
        1
    );
    assert!(
        c.ledger_entries()
            .get(readonly[0].account_key())
            .await?
            .is_none()
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn plugin_attaches_to_submit() -> TestResult {
    let c = client();
    let payer = funded(&c).await?;
    let plugin = FeeBumpPlugin::signed_by(&payer, 200);
    assert_eq!(plugin.id(), FEE_BUMP_PLUGIN_ID);
    let original = c.invoke_pipeline();
    assert_eq!(original.plugins().count(), 0);
    let p = original.with_plugin(plugin);
    assert_eq!(p.plugins().count(), 1);
    assert_eq!(p.steps.send_transaction.id(), FEE_BUMP_PLUGIN_TARGET);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn muxed_sponsor() -> TestResult {
    let c = client();
    let payer = funded(&c).await?;
    let actor = funded(&c).await?;
    let token = native(&c).await?;
    let mux = muxed_account(&payer.public_key(), 1234);
    let plugin = FeeBumpPlugin::new(FeeBumpConfig::new(mux.clone(), 200, payer));
    let p = c.invoke_pipeline().with_plugin(plugin);
    let s = p
        .run(signed(&actor).operation(token.call(TokenMethod::Decimals, vec![])?.operation()))
        .await?;
    assert_eq!(s.return_value, Some(ScVal::U32(7)));
    assert_eq!(tx::source(&s.response.envelope_xdr), mux);
    assert_eq!(
        inner(&s.response.envelope_xdr).source_account,
        actor.public_key().into()
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn fee_bump_plugin_identity_and_payer() -> TestResult {
    let c = client();
    let payer = funded(&c).await?;
    let plugin = FeeBumpPlugin::signed_by(&payer, 10_000_000);
    assert_eq!(plugin.id(), FEE_BUMP_PLUGIN_ID);
    assert_eq!(plugin.config.source, payer.public_key().into());
    assert_eq!(plugin.config.base_fee, 10_000_000);
    Ok(())
}
