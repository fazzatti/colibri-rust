use super::*;
fn plugin() -> FeeBumpPlugin {
    FeeBumpPlugin::signed_by(&payer(), 250)
}
fn bump_input() -> FeeBumpInput {
    FeeBumpInput {
        config: FeeBumpConfig::signed_by(&payer(), 250),
        transaction: signed(),
    }
}

#[test]
fn identifiers() {
    assert_eq!(plugin().id(), "FeeBumpPlugin");
    assert_eq!(FEE_BUMP_PLUGIN_TARGET, "send-transaction");
    assert_eq!(client().fee_bump_pipeline().id(), "FeeBumpPipeline")
}

#[test]
fn attach() {
    let p = client().invoke_pipeline().with_plugin(plugin());
    assert_eq!(p.plugins().next().unwrap().id(), FEE_BUMP_PLUGIN_ID);
    assert_eq!(p.steps.send_transaction.id(), FEE_BUMP_PLUGIN_TARGET);
}

#[tokio::test]
async fn wrap_and_sign_outer_only() {
    let t = signed();
    let result = plugin().wrap(&client(), t.clone()).await.unwrap();
    assert_eq!(tx::total_fee(&result), 500);
    assert_eq!(tx::source(&result), payer().public_key().into());
    let TransactionEnvelope::TxFeeBump(bump) = result else {
        panic!()
    };
    assert_eq!(TransactionEnvelope::Tx(tx::inner(&bump).clone()), t);
    assert_eq!(bump.signatures.len(), 1);
}

#[tokio::test]
async fn preserve_non_transaction_fields() {
    let c = client();
    let mut request = send(c.clone());
    request.options.use_transaction_timeout = false;
    let out = plugin()
        .before_send(request, &c.classic_pipeline().context())
        .await
        .unwrap();
    assert!(!out.options.use_transaction_timeout);
    assert_eq!(c.network(), out.client.network());
    assert!(tx::is_fee_bump(&out.transaction))
}

#[test]
fn package_identifier() {
    assert_eq!(PLG_FBP_002.source, "@colibri/plugin-fee-bump")
}

#[tokio::test]
async fn nested_bump() {
    let tx = tx::wrap_fee_bump(&signed(), payer().public_key(), 200).unwrap();
    assert!(
        plugin()
            .wrap(&client(), tx)
            .await
            .unwrap_err()
            .is(PLG_FBP_002)
    );
}

#[tokio::test]
async fn missing_passphrase() {
    let c = client();
    let invalid =
        Client::with_clients(NetworkConfig::custom(""), c.rpc().clone(), c.http().clone());
    assert!(
        plugin()
            .wrap(&invalid, signed())
            .await
            .unwrap_err()
            .is(PLG_FBP_001)
    )
}

#[test]
fn invalid_network() {
    assert!(
        FeeBumpPipeline::from_network(NetworkConfig::custom(""))
            .err()
            .unwrap()
            .is(PLG_FBP_001)
    )
}

#[test]
fn converts_input() {
    let p = client().fee_bump_pipeline();
    let wrapped = connectors::fee_to_wrap(bump_input(), &p.context()).unwrap();
    assert_eq!(wrapped.base_fee, 250);
    assert_eq!(wrapped.fee_source, payer().public_key().into());
    assert_eq!(wrapped.transaction, signed());
}

#[tokio::test]
async fn wrap_to_requirements() {
    let p = client().fee_bump_pipeline();
    let ctx = p.context();
    let tx = tx::wrap_fee_bump(&signed(), payer().public_key(), 250).unwrap();
    assert_eq!(
        p.steps
            .wrap_to_requirements
            .run_with(&ctx, tx.clone())
            .await
            .unwrap(),
        tx
    );
}

#[tokio::test]
async fn requirements_use_outer_source() {
    let p = client().fee_bump_pipeline();
    let ctx = p.context();
    let result = p.run_with(&ctx, bump_input()).await.unwrap();
    let step = ctx.get("fee-bump-envelope-to-sign-envelope").unwrap();
    let signed = step
        .output::<stellar_colibri::steps::SignEnvelopeInput>()
        .unwrap();
    assert_eq!(signed.requirements[0].address, payer().public_key());
    assert_eq!(signed.signers.envelopes.len(), 1);
    assert_eq!(signed.passphrase, client().passphrase());
    assert_eq!(signer::signatures(&result).len(), 1);
    assert!(run_resources(&ctx).is_empty());
}

#[test]
fn missing_step() {
    let ctx = client().fee_bump_pipeline().context();
    assert!(
        connectors::fee_to_sign(vec![], &ctx)
            .err()
            .unwrap()
            .is(GEN_000)
    );
}

#[tokio::test]
async fn missing_signer_context() {
    let p = client().fee_bump_pipeline();
    let ctx = p.context();
    let wrap = stellar_colibri::steps::WrapFeeBumpInput {
        transaction: signed(),
        fee_source: payer().public_key().into(),
        base_fee: 250,
    };
    p.steps.wrap_fee_bump.run_with(&ctx, wrap).await.unwrap();
    assert!(
        connectors::fee_to_sign(vec![], &ctx)
            .err()
            .unwrap()
            .is(GEN_000)
    );
}
