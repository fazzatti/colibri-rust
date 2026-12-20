use super::*;
use stellar_colibri::{asset::TrustlineFlags, predicates::*, strkey::muxed_account};
async fn restricted(c: &Client) -> SetupResult<LocalSigner> {
    let issuer = funded(c).await?;
    set_flags(
        c,
        &issuer,
        AccountFlags::RequiredFlag as u32
            | AccountFlags::RevocableFlag as u32
            | AccountFlags::ClawbackEnabledFlag as u32,
    )
    .await?;
    Ok(issuer)
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn exact_balance_and_sac_bridge() -> TestResult {
    let c = client();
    let issuer = restricted(&c).await?;
    let user = funded(&c).await?;
    let payer = funded(&c).await?;
    let asset = issued(&c, &issuer);
    let id = user.public_key();
    assert!(asset.balance(&id).await.unwrap_err().is(STAS_016));
    assert!(
        asset
            .balance(&issuer.public_key())
            .await
            .unwrap_err()
            .is(STAS_015)
    );
    asset.change_trust("100", signed(&user)).await?;
    assert_eq!(asset.balance(&id).await?, 0);
    assert!(!asset.authorized(&id).await?);
    asset
        .set_trust_line_flags(
            &id,
            TrustlineFlags {
                authorized: Some(true),
                ..Default::default()
            },
            signed(&issuer),
        )
        .await?;
    assert!(asset.authorized(&id).await?);
    let sent = asset
        .mint(id.clone(), "12.3456789", jointly(&payer, &issuer))
        .await?;
    assert_eq!(
        tx::operations(&sent.submission.response.envelope_xdr)[0].source_account,
        Some(issuer.public_key().into())
    );
    assert_eq!(asset.balance(&id).await?, 123_456_789);
    let sac = asset.to_contract()?;
    sac.deploy(signed(&issuer)).await?;
    assert_eq!(
        sac.balance(&user.address()).await?,
        i128::from(asset.balance(&id).await?)
    );
    asset.burn("12.3456789", signed(&user)).await?;
    assert_eq!(asset.balance(&id).await?, 0);
    let xlm = c.native_xlm();
    assert_eq!(
        xlm.balance(&id).await?,
        c.ledger_entries().account(&id).await?.balance
    );
    assert!(xlm.authorized(&id).await?);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn issued_lifecycle() -> TestResult {
    let c = client();
    let issuer = restricted(&c).await?;
    let holder = funded(&c).await?;
    let payer = funded(&c).await?;
    let asset = issued(&c, &issuer);
    let id = holder.public_key();
    assert!(asset.get_trustline(&id).await?.is_none());
    assert_eq!(
        asset.get_issuer().await?.unwrap().account_id,
        issuer.public_key()
    );
    assert!(
        issued(&c, &LocalSigner::generate_random())
            .get_issuer()
            .await
            .unwrap_err()
            .is(LDE_009)
    );
    asset.change_trust("1000", signed(&holder)).await?;
    assert_eq!(
        asset.get_trustline(&id).await?.unwrap().limit,
        10_000_000_000
    );
    asset
        .set_trust_line_flags(
            &id,
            TrustlineFlags {
                authorized: Some(true),
                ..Default::default()
            },
            jointly(&payer, &issuer),
        )
        .await?;
    asset.transfer(id.clone(), "10", signed(&issuer)).await?;
    assert_eq!(asset.balance(&id).await?, 100_000_000);
    asset.clawback(id.clone(), "3", signed(&issuer)).await?;
    assert_eq!(asset.balance(&id).await?, 70_000_000);
    asset
        .transfer(issuer.public_key(), "7", signed(&holder))
        .await?;
    assert_eq!(asset.balance(&id).await?, 0);
    asset.change_trust("0", signed(&holder)).await?;
    assert!(asset.get_trustline(&id).await?.is_none());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn muxed_payment_source() -> TestResult {
    let c = client();
    let holder = funded(&c).await?;
    let channel = funded(&c).await?;
    let recipient = funded(&c).await?;
    let source = muxed_account(&holder.public_key(), 42);
    let xlm = c.native_xlm();
    let id = recipient.public_key();
    let before = xlm.balance(&id).await?;
    let tx = xlm
        .transfer(
            id.clone(),
            "1.25",
            jointly(&channel, &holder).operation_source(source.clone()),
        )
        .await?;
    let env = &tx.submission.response.envelope_xdr;
    assert_eq!(tx::source(env), channel.public_key().into());
    assert_eq!(tx::operations(env)[0].source_account, Some(source));
    assert_eq!(xlm.balance(&id).await? - before, 12_500_000);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn preserve_liabilities_when_revoking() -> TestResult {
    let c = client();
    let issuer = restricted(&c).await?;
    let holder = funded(&c).await?;
    let payer = funded(&c).await?;
    let asset = issued(&c, &issuer);
    let id = holder.public_key();
    let config = jointly(&payer, &issuer);
    assert!(
        asset
            .set_authorized(&id, false, config.clone())
            .await
            .unwrap_err()
            .is(STAS_022)
    );
    asset.change_trust(Amount::MAX, signed(&holder)).await?;
    asset.set_authorized(&id, false, config.clone()).await?;
    let flags = asset.get_trustline(&id).await?.unwrap().flags();
    assert!(!flags.authorized);
    assert!(!flags.authorized_to_maintain_liabilities);
    asset.set_authorized(&id, true, config.clone()).await?;
    asset.mint(id.clone(), "10", signed(&issuer)).await?;
    let sell = ManageSellOfferOp {
        selling: asset.asset().clone(),
        buying: Asset::Native,
        amount: 10_000_000,
        price: Price { n: 2, d: 1 },
        offer_id: 0,
    };
    c.classic(signed(&holder).operation(op(OperationBody::ManageSellOffer(sell))))
        .await?;
    let before = asset.get_trustline(&id).await?.unwrap();
    assert_eq!(before.liabilities().unwrap().selling, 10_000_000);
    asset.set_authorized(&id, false, config).await?;
    assert!(!asset.authorized(&id).await?);
    let after = asset.get_trustline(&id).await?.unwrap();
    assert_eq!(before.liabilities(), after.liabilities());
    assert_eq!(
        before.flags().clawback_enabled,
        after.flags().clawback_enabled
    );
    assert!(after.flags().authorized_to_maintain_liabilities);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn predicate_rejects_early_reclaim() -> TestResult {
    let c = client();
    let holder = funded(&c).await?;
    let recipient = funded(&c).await?;
    let deadline = before_absolute_time(tx::unix_seconds() + 3600)?;
    let recipient_predicate = and(
        deadline.clone(),
        or(unconditional(), before_relative_time(600)?)?,
    )?;
    let claimants = vec![
        claimant(recipient.public_key(), recipient_predicate)?,
        claimant(holder.public_key(), not(deadline)?)?,
    ];
    let created = c
        .native_xlm()
        .create_claimable_balance("2", claimants, signed(&holder))
        .await?;
    let OperationResultTr::CreateClaimableBalance(CreateClaimableBalanceResult::Success(id)) =
        &created.operations[0].result
    else {
        panic!()
    };
    let key = keys::claimable_balance(&id.to_string().parse()?);
    assert_eq!(
        c.ledger_entries().get(key.clone()).await?.unwrap().amount,
        20_000_000
    );
    let early = c
        .classic(signed(&holder).operation(claim(id.clone(), holder.public_key())))
        .await;
    assert!(early.is_err());
    let receipt = c
        .classic(signed(&recipient).operation(claim(id.clone(), recipient.public_key())))
        .await?;
    assert_eq!(
        receipt.operations[0].operation,
        OperationType::ClaimClaimableBalance
    );
    assert!(c.ledger_entries().get(key).await?.is_none());
    Ok(())
}
use stellar_colibri::{
    ClassicOutcome,
    plugins::{ChannelAccountsPlugin, FeeBumpPlugin},
};
fn memo_user(signer: &LocalSigner) -> TransactionConfig {
    signed(signer).memo(tx::text_memo("asset workflow").unwrap())
}
fn check_sources(
    outcome: &ClassicOutcome,
    channel: &LocalSigner,
    payer: &LocalSigner,
    actor: &LocalSigner,
) {
    let envelope = &outcome.submission.response.envelope_xdr;
    assert_eq!(tx::source(envelope), payer.public_key().into());
    let TransactionEnvelope::TxFeeBump(bump) = envelope else {
        panic!()
    };
    let inner = tx::inner(bump);
    assert_eq!(inner.tx.source_account, channel.public_key().into());
    assert_eq!(
        inner.tx.operations[0].source_account,
        Some(actor.public_key().into())
    );
    assert_eq!(inner.tx.memo, tx::text_memo("asset workflow").unwrap());
    assert_eq!(inner.signatures.len(), 2);
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn all_classic_actions_with_plugins() -> TestResult {
    let c = client();
    let issuer = restricted(&c).await?;
    let holder = funded(&c).await?;
    let payer = funded(&c).await?;
    let channel = funded(&c).await?;
    let plugin = ChannelAccountsPlugin::new([channel.clone().into()]);
    let token = issued(&c, &issuer)
        .with_plugin(plugin.clone())
        .with_plugin(FeeBumpPlugin::signed_by(&payer, 200));
    assert_eq!(token.transaction_pipe.plugins().count(), 2);
    let id = holder.public_key();
    let trust = token.change_trust("10", memo_user(&holder)).await?;
    check_sources(&trust, &channel, &payer, &holder);
    let flags = token
        .set_trust_line_flags(
            &id,
            TrustlineFlags {
                authorized: Some(true),
                ..Default::default()
            },
            memo_user(&issuer),
        )
        .await?;
    check_sources(&flags, &channel, &payer, &issuer);
    let mint = token.mint(id.clone(), "3", memo_user(&issuer)).await?;
    check_sources(&mint, &channel, &payer, &issuer);
    let revoke = token.set_authorized(&id, false, memo_user(&issuer)).await?;
    check_sources(&revoke, &channel, &payer, &issuer);
    let grant = token.set_authorized(&id, true, memo_user(&issuer)).await?;
    check_sources(&grant, &channel, &payer, &issuer);
    let clawback = token.clawback(id.clone(), "1", memo_user(&issuer)).await?;
    check_sources(&clawback, &channel, &payer, &issuer);
    let burn = token.burn("2", memo_user(&holder)).await?;
    check_sources(&burn, &channel, &payer, &holder);
    let remove = token.change_trust("0", memo_user(&holder)).await?;
    check_sources(&remove, &channel, &payer, &holder);
    assert!(token.get_trustline(&id).await?.is_none());
    assert_eq!(plugin.pool.stats().active, 0);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn native_claim_with_plugins() -> TestResult {
    let c = client();
    let holder = funded(&c).await?;
    let payer = funded(&c).await?;
    let channel = funded(&c).await?;
    let recipient = funded(&c).await?;
    let token = c
        .native_xlm()
        .with_plugin(ChannelAccountsPlugin::new([channel.clone().into()]))
        .with_plugin(FeeBumpPlugin::signed_by(&payer, 200));
    let before = token.balance(&recipient.public_key()).await?;
    let claimants = vec![claimant(recipient.public_key(), unconditional())?];
    let params = jointly(&payer, &holder)
        .memo(tx::text_memo("asset workflow")?)
        .operation_source(holder.public_key());
    let creation = token
        .create_claimable_balance("2", claimants, params)
        .await?;
    check_sources(&creation, &channel, &payer, &holder);
    let OperationResultTr::CreateClaimableBalance(CreateClaimableBalanceResult::Success(id)) =
        &creation.operations[0].result
    else {
        panic!()
    };
    let key = keys::claimable_balance(id);
    assert_eq!(
        c.ledger_entries().get(key.clone()).await?.unwrap().amount,
        20_000_000
    );
    let result = token
        .transaction_pipe
        .run(memo_user(&recipient).operation(claim(id.clone(), recipient.public_key())))
        .await?;
    check_sources(&result, &channel, &payer, &recipient);
    assert_eq!(
        token.balance(&recipient.public_key()).await?,
        before + 20_000_000
    );
    assert!(c.ledger_entries().get(key).await?.is_none());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn credit_claim_with_plugins() -> TestResult {
    let c = client();
    let issuer = restricted(&c).await?;
    let holder = funded(&c).await?;
    let payer = funded(&c).await?;
    let channel = funded(&c).await?;
    let recipient = funded(&c).await?;
    let token = issued(&c, &issuer)
        .with_plugin(ChannelAccountsPlugin::new([channel.clone().into()]))
        .with_plugin(FeeBumpPlugin::signed_by(&payer, 200));
    token.change_trust(Amount::MAX, signed(&holder)).await?;
    token.change_trust(Amount::MAX, signed(&recipient)).await?;
    token
        .set_authorized(&holder.public_key(), true, signed(&issuer))
        .await?;
    token
        .set_authorized(&recipient.public_key(), true, signed(&issuer))
        .await?;
    token
        .mint(holder.public_key(), "2", signed(&issuer))
        .await?;
    let claimants = vec![claimant(recipient.public_key(), unconditional())?];
    let params = jointly(&issuer, &holder)
        .memo(tx::text_memo("asset workflow")?)
        .operation_source(holder.public_key());
    let creation = token
        .create_claimable_balance("2", claimants, params)
        .await?;
    check_sources(&creation, &channel, &payer, &holder);
    let OperationResultTr::CreateClaimableBalance(CreateClaimableBalanceResult::Success(id)) =
        &creation.operations[0].result
    else {
        panic!()
    };
    let key = keys::claimable_balance(id);
    assert_eq!(
        c.ledger_entries().get(key.clone()).await?.unwrap().amount,
        20_000_000
    );
    let result = token
        .transaction_pipe
        .run(memo_user(&recipient).operation(claim(id.clone(), recipient.public_key())))
        .await?;
    check_sources(&result, &channel, &payer, &recipient);
    assert_eq!(token.balance(&holder.public_key()).await?, 0);
    assert_eq!(token.balance(&recipient.public_key()).await?, 20_000_000);
    assert!(c.ledger_entries().get(key).await?.is_none());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn resolve_issued_asset_using_configured_endpoint() -> TestResult {
    let c = client();
    let issuer = funded(&c).await?;
    let asset = issued(&c, &issuer).to_contract()?;
    asset.deploy(signed(&issuer)).await?;
    let resolved =
        StellarAssetContract::from_contract_id(Client::new(c.network().clone())?, asset.id())
            .await?;
    assert_eq!(resolved.issuer(), Some(&issuer.public_key()));
    assert_eq!(resolved.asset(), asset.asset());
    Ok(())
}
