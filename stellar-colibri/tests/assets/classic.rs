use super::*;
use stellar_colibri::{predicates, rpc};
fn claimant() -> Claimant {
    predicates::claimant(other(), predicates::unconditional()).unwrap()
}
fn down() -> Rpc {
    let rpc = Rpc::default();
    rpc.push(Err(rpc::SERVER.failure()));
    rpc
}

#[test]
fn native_identity() {
    let asset = StellarAsset::native_xlm(client());
    assert_eq!(asset.asset(), &Asset::Native);
    assert_eq!(asset.code(), "XLM");
    assert_eq!(asset.symbol(), "XLM");
    assert_eq!(asset.decimals(), 7);
    assert_eq!(asset.to_string(), "native");
    assert!(asset.is_native());
    assert_eq!(asset.issuer(), None);
    assert_eq!(asset.parse_amount("1.01").unwrap().stroops(), 10_100_000);
    assert_eq!(
        asset.format_amount(Amount::from_stroops(123).unwrap()),
        "0.0000123"
    );
    assert!(asset.to_contract().unwrap().is_native_xlm());
}

#[test]
fn issued_identity() {
    let asset = StellarAsset::new(client(), "USD", &issuer().public_key().to_string()).unwrap();
    assert!(!asset.is_native());
    assert_eq!(asset.asset(), &usd());
    assert_eq!(asset.issuer(), Some(&issuer().public_key()));
    assert_eq!(
        StellarAsset::from_canonical(client(), &asset.to_string())
            .unwrap()
            .asset(),
        &usd()
    );
}

#[tokio::test]
async fn issuer_balance() {
    assert!(
        issued()
            .balance(&issuer().public_key())
            .await
            .unwrap_err()
            .is(STAS_015)
    )
}

#[tokio::test]
async fn issuer_authorization() {
    assert!(
        issued()
            .authorized(&issuer().public_key())
            .await
            .unwrap_err()
            .is(STAS_015)
    )
}

#[tokio::test]
async fn missing_line() {
    assert!(
        Rpc::new([batch([])])
            .client()
            .asset(usd())
            .balance(&user().public_key())
            .await
            .unwrap_err()
            .is(STAS_016)
    )
}

#[tokio::test]
async fn native_transport_error() {
    assert!(
        down()
            .client()
            .native_xlm()
            .balance(&other())
            .await
            .unwrap_err()
            .is(STAS_017)
    )
}

#[tokio::test]
async fn native_missing_account() {
    let xlm = Rpc::new([batch([])]).client().native_xlm();
    assert!(xlm.balance(&other()).await.unwrap_err().is(LDE_009))
}

#[tokio::test]
async fn issued_transport_error() {
    assert!(
        down()
            .client()
            .asset(usd())
            .balance(&user().public_key())
            .await
            .unwrap_err()
            .is(STAS_012)
    )
}

#[tokio::test]
async fn issuer_payment() {
    let rpc = Rpc::new([rejected()]);
    let err = rpc
        .client()
        .asset(usd())
        .mint(other(), "1", both())
        .await
        .unwrap_err();
    assert!(err.is(STX_006), "{err:?}");
    let op = operation(&rpc, 0);
    assert_eq!(op.source_account, Some(issuer().public_key().into()));
    assert_eq!(
        op.body,
        OperationBody::Payment(PaymentOp {
            asset: usd(),
            amount: 10_000_000,
            destination: other().into()
        })
    );
}

#[tokio::test]
async fn return_to_issuer() {
    let rpc = Rpc::new([rejected()]);
    let err = rpc
        .client()
        .asset(usd())
        .burn("0.000002", cfg())
        .await
        .unwrap_err();
    assert!(err.is(STX_006), "{err:?}");
    assert_eq!(
        operation(&rpc, 0).body,
        OperationBody::Payment(PaymentOp {
            asset: usd(),
            amount: 20,
            destination: issuer().public_key().into()
        })
    );
}

#[tokio::test]
async fn bound_client() {
    let rpc = Rpc::new([batch([account(issuer().public_key(), 3)])]);
    let a = rpc.client().asset(usd());
    assert_eq!(a.get_issuer().await.unwrap().unwrap().seq_num.0, 3);
    assert_eq!(a.transaction_pipe.id(), "ClassicTransactionPipeline");
    assert_eq!(a.client().network(), &NetworkConfig::testnet());
    assert_eq!(rpc.called(), ["getLedgerEntries"])
}

#[test]
fn native_code_mismatch() {
    assert!(
        StellarAsset::new(client(), "USD", "native")
            .err()
            .unwrap()
            .is(STAS_013)
    )
}

#[test]
fn explicit_native() {
    assert!(
        StellarAsset::new(client(), "XLM", "native")
            .unwrap()
            .is_native()
    )
}

#[test]
fn invalid_code() {
    assert!(
        StellarAsset::new(client(), "!", &other().to_string())
            .err()
            .unwrap()
            .is(STAS_001)
    )
}

#[test]
fn invalid_issuer() {
    assert!(
        StellarAsset::new(client(), "USD", "x")
            .err()
            .unwrap()
            .is(STAS_001)
    )
}

#[test]
fn missing_rpc() {
    assert!(
        StellarAsset::from_network(NetworkConfig::custom("test"), usd())
            .err()
            .unwrap()
            .is(STAS_002)
    )
}

#[test]
fn invalid_rpc() {
    let mut n = NetworkConfig::custom("test");
    n.set_rpc_url("bad").unwrap();
    assert!(
        StellarAsset::from_network(n, usd())
            .err()
            .unwrap()
            .is(STAS_003)
    )
}

#[test]
fn valid_rpc() {
    assert!(StellarAsset::from_network(NetworkConfig::testnet(), usd()).is_ok())
}

#[test]
fn invalid_identity() {
    assert!(
        StellarAsset::from_canonical(client(), "XLM")
            .err()
            .unwrap()
            .is(STAS_014)
    )
}

#[tokio::test]
async fn no_issuer() {
    assert!(native().get_issuer().await.unwrap().is_none())
}

#[tokio::test]
async fn no_line() {
    assert!(native().get_trustline(&other()).await.unwrap().is_none())
}

#[tokio::test]
async fn cannot_trust_xlm() {
    assert!(
        native()
            .change_trust("100", cfg())
            .await
            .unwrap_err()
            .is(STAS_004)
    )
}

#[tokio::test]
async fn no_trust_flags() {
    assert!(
        native()
            .set_trust_line_flags(&other(), Default::default(), cfg())
            .await
            .unwrap_err()
            .is(STAS_007)
    )
}

#[tokio::test]
async fn no_clawback() {
    assert!(
        native()
            .clawback(other(), "1", cfg())
            .await
            .unwrap_err()
            .is(STAS_009)
    )
}

#[tokio::test]
async fn no_mint() {
    assert!(
        native()
            .mint(other(), "1", cfg())
            .await
            .unwrap_err()
            .is(STAS_019)
    )
}

#[tokio::test]
async fn no_burn() {
    assert!(native().burn("1", cfg()).await.unwrap_err().is(STAS_020))
}

#[tokio::test]
async fn invalid_limit() {
    assert!(
        issued()
            .change_trust("-1", cfg())
            .await
            .unwrap_err()
            .is(STAS_005)
    )
}

#[tokio::test]
async fn zero_payment() {
    assert!(
        issued()
            .transfer(other(), Amount::ZERO, cfg())
            .await
            .unwrap_err()
            .is(STAS_006)
    )
}

#[tokio::test]
async fn invalid_payment() {
    assert!(
        issued()
            .transfer(other(), "bad", cfg())
            .await
            .unwrap_err()
            .is(STAS_006)
    )
}

#[tokio::test]
async fn invalid_flags() {
    let flags = TrustlineFlags {
        authorized: Some(true),
        maintain_liabilities: Some(true),
        clawback_enabled: None,
    };
    assert!(
        issued()
            .set_trust_line_flags(&other(), flags, cfg())
            .await
            .unwrap_err()
            .is(STAS_008)
    )
}

#[tokio::test]
async fn invalid_clawback() {
    assert!(
        issued()
            .clawback(other(), "bad", cfg())
            .await
            .unwrap_err()
            .is(STAS_010)
    )
}

#[tokio::test]
async fn issuer_error() {
    assert!(
        down()
            .client()
            .asset(usd())
            .get_issuer()
            .await
            .unwrap_err()
            .is(STAS_011)
    )
}

#[tokio::test]
async fn trustline_error() {
    assert!(
        down()
            .client()
            .asset(usd())
            .get_trustline(&other())
            .await
            .unwrap_err()
            .is(STAS_012)
    )
}

#[tokio::test]
async fn set_trust_limit() {
    let rpc = Rpc::new([rejected()]);
    let err = rpc
        .client()
        .asset(usd())
        .change_trust(String::from("123"), cfg())
        .await
        .unwrap_err();
    assert!(err.is(STX_006));
    let op = operation(&rpc, 0);
    assert_eq!(op.source_account, Some(user().public_key().into()));
    assert_eq!(
        op.body,
        OperationBody::ChangeTrust(ChangeTrustOp {
            line: change_trust_asset(&usd()),
            limit: 1_230_000_000
        })
    );
}

#[tokio::test]
async fn trustline_removal() {
    let rpc = Rpc::new([rejected()]);
    let err = rpc
        .client()
        .asset(usd())
        .change_trust(Amount::ZERO, both().operation_source(issuer().public_key()))
        .await
        .unwrap_err();
    assert!(err.is(STX_006));
    let op = operation(&rpc, 0);
    assert_eq!(op.source_account, Some(issuer().public_key().into()));
    assert_eq!(
        op.body,
        OperationBody::ChangeTrust(ChangeTrustOp {
            line: change_trust_asset(&usd()),
            limit: 0
        })
    );
}

#[tokio::test]
async fn classic_clawback() {
    let rpc = Rpc::new([rejected()]);
    let err = rpc
        .client()
        .asset(usd())
        .clawback(other(), "1.5", both())
        .await
        .unwrap_err();
    assert!(err.is(STX_006));
    let op = operation(&rpc, 0);
    assert_eq!(op.source_account, Some(issuer().public_key().into()));
    assert_eq!(
        op.body,
        OperationBody::Clawback(ClawbackOp {
            asset: usd(),
            from: other().into(),
            amount: 15_000_000
        })
    );
}

#[tokio::test]
async fn flag_masks() {
    let rpc = Rpc::new([rejected()]);
    let flags = TrustlineFlags {
        authorized: Some(true),
        maintain_liabilities: Some(false),
        clawback_enabled: Some(false),
    };
    let err = rpc
        .client()
        .asset(usd())
        .set_trust_line_flags(&other(), flags, both())
        .await
        .unwrap_err();
    assert!(err.is(STX_006));
    let op = operation(&rpc, 0);
    assert_eq!(op.source_account, Some(issuer().public_key().into()));
    assert_eq!(
        op.body,
        OperationBody::SetTrustLineFlags(SetTrustLineFlagsOp {
            asset: usd(),
            trustor: other(),
            set_flags: 1,
            clear_flags: 6
        })
    );
}

#[test]
fn stable_codes() {
    assert_eq!(ErrorCode::lookup("STAS_023"), Some(STAS_023));
    assert_ne!(STAS_001, STAS_002)
}

#[tokio::test]
async fn native_authorization() {
    assert!(
        native()
            .set_authorized(&other(), true, cfg())
            .await
            .unwrap_err()
            .is(STAS_021)
    )
}

#[tokio::test]
async fn grant() {
    let rpc = Rpc::new([rejected()]);
    let err = rpc
        .client()
        .asset(usd())
        .set_authorized(&other(), true, both())
        .await
        .unwrap_err();
    assert!(err.is(STX_006));
    assert_eq!(
        operation(&rpc, 0).body,
        OperationBody::SetTrustLineFlags(SetTrustLineFlagsOp {
            trustor: other(),
            asset: usd(),
            clear_flags: 2,
            set_flags: 1
        })
    );
}

#[tokio::test]
async fn no_prior_approval() {
    let rpc = Rpc::new([batch([line(0)]), rejected()]);
    let err = rpc
        .client()
        .asset(usd())
        .set_authorized(&user().public_key(), false, both())
        .await
        .unwrap_err();
    assert!(err.is(STX_006));
    let OperationBody::SetTrustLineFlags(v) = operation(&rpc, 1).body else {
        panic!()
    };
    assert_eq!((v.clear_flags, v.set_flags), (3, 0));
}

#[tokio::test]
async fn authorized_to_liabilities() {
    let rpc = Rpc::new([batch([line(1)]), rejected()]);
    assert!(
        rpc.client()
            .asset(usd())
            .set_authorized(&user().public_key(), false, both())
            .await
            .unwrap_err()
            .is(STX_006)
    );
    let OperationBody::SetTrustLineFlags(v) = operation(&rpc, 1).body else {
        panic!()
    };
    assert_eq!((v.clear_flags, v.set_flags), (1, 2));
}

#[tokio::test]
async fn preserve_liabilities() {
    let rpc = Rpc::new([batch([line(2)]), rejected()]);
    assert!(
        rpc.client()
            .asset(usd())
            .set_authorized(&user().public_key(), false, both())
            .await
            .unwrap_err()
            .is(STX_006)
    );
    let OperationBody::SetTrustLineFlags(v) = operation(&rpc, 1).body else {
        panic!()
    };
    assert_eq!((v.clear_flags, v.set_flags), (1, 2));
}

#[tokio::test]
async fn missing_revoke() {
    assert!(
        Rpc::new([batch([])])
            .client()
            .asset(usd())
            .set_authorized(&other(), false, cfg())
            .await
            .unwrap_err()
            .is(STAS_022)
    )
}

#[tokio::test]
async fn failed_revoke_read() {
    assert!(
        down()
            .client()
            .asset(usd())
            .set_authorized(&other(), false, cfg())
            .await
            .unwrap_err()
            .is(STAS_012)
    )
}

#[tokio::test]
async fn create_claim() {
    let rpc = Rpc::new([rejected()]);
    assert!(
        rpc.client()
            .asset(usd())
            .create_claimable_balance("1", vec![claimant()], cfg())
            .await
            .unwrap_err()
            .is(STX_006)
    );
    let op = operation(&rpc, 0);
    assert_eq!(op.source_account, Some(user().public_key().into()));
    let OperationBody::CreateClaimableBalance(v) = op.body else {
        panic!()
    };
    assert_eq!(v.asset, usd());
    assert_eq!(v.amount, 10_000_000);
    assert_eq!(v.claimants.as_slice(), &[claimant()]);
}

#[tokio::test]
async fn create_with_source() {
    let rpc = Rpc::new([rejected()]);
    let config = both().operation_source(issuer().public_key());
    assert!(
        rpc.client()
            .native_xlm()
            .create_claimable_balance("1", vec![claimant()], config)
            .await
            .unwrap_err()
            .is(STX_006)
    );
    assert_eq!(
        operation(&rpc, 0).source_account,
        Some(issuer().public_key().into())
    );
}

#[tokio::test]
async fn no_claimants() {
    assert!(
        issued()
            .create_claimable_balance("1", vec![], cfg())
            .await
            .unwrap_err()
            .is(STAS_023)
    )
}

#[tokio::test]
async fn many_claimants() {
    assert!(
        issued()
            .create_claimable_balance("1", vec![claimant(); 11], cfg())
            .await
            .unwrap_err()
            .is(STAS_023)
    )
}

#[tokio::test]
async fn invalid_claimant() {
    let claimant = Claimant::ClaimantTypeV0(ClaimantV0 {
        destination: other(),
        predicate: ClaimPredicate::Not(None),
    });
    assert!(
        issued()
            .create_claimable_balance("1", vec![claimant], cfg())
            .await
            .unwrap_err()
            .is(STAS_023)
    )
}

#[tokio::test]
async fn invalid_claim_amount() {
    assert!(
        issued()
            .create_claimable_balance("0", vec![claimant()], cfg())
            .await
            .unwrap_err()
            .is(STAS_023)
    )
}
struct Named(&'static str);
impl TransactionPlugin for Named {
    fn id(&self) -> &str {
        self.0
    }
}

#[test]
fn attached_plugins() {
    let asset = issued()
        .with_plugin(Named("first"))
        .with_plugin(Named("second"));
    assert_eq!(
        asset
            .transaction_pipe
            .plugins()
            .map(|p| p.id())
            .collect::<Vec<_>>(),
        ["first", "second"]
    );
}

#[tokio::test]
async fn read_balance() {
    let rpc = Rpc::new([batch([line(1)]), batch([line(1)])]);
    let t = rpc.client().asset(usd());
    assert_eq!(t.balance(&user().public_key()).await.unwrap(), 55);
    assert!(t.authorized(&user().public_key()).await.unwrap())
}

#[tokio::test]
async fn native_balance() {
    let rpc = Rpc::new([batch([account(other(), 5)])]);
    assert_eq!(
        rpc.client().native_xlm().balance(&other()).await.unwrap(),
        100_000_000_000
    )
}
#[test]
fn empty_passphrase_cannot_bind() {
    let base = client();
    let invalid = Client::with_clients(
        NetworkConfig::custom(""),
        base.rpc().clone(),
        base.http().clone(),
    );
    let error = invalid.native_xlm().to_contract().err().unwrap();
    assert!(error.is(STAS_018));
}

#[tokio::test]
async fn trustline_with_decimal() {
    let rpc = Rpc::new([rejected()]);
    assert!(
        rpc.client()
            .asset(usd())
            .change_trust("10", cfg())
            .await
            .unwrap_err()
            .is(STX_006)
    );
    assert_eq!(
        operation(&rpc, 0).body,
        OperationBody::ChangeTrust(ChangeTrustOp {
            line: change_trust_asset(&usd()),
            limit: 100_000_000
        })
    );
}
#[tokio::test]
async fn decimal_zero_removes_trust() {
    let rpc = Rpc::new([rejected()]);
    let err = rpc
        .client()
        .asset(usd())
        .change_trust("0", cfg())
        .await
        .unwrap_err();
    assert!(err.is(STX_006));
    assert_eq!(
        operation(&rpc, 0).body,
        OperationBody::ChangeTrust(ChangeTrustOp {
            line: change_trust_asset(&usd()),
            limit: 0
        })
    );
}

#[test]
fn batch_payment_preserves_independent_muxed_source_and_destination() {
    let source = stellar_colibri::strkey::muxed_account(&user().public_key(), 45);
    let destination = stellar_colibri::strkey::muxed_account(&other(), 78);
    let op = issued()
        .transfer_operation(destination.clone(), "17.0000001", Some(source.clone()))
        .unwrap();
    assert_eq!(op.source_account, Some(source));
    assert_eq!(
        op.body,
        OperationBody::Payment(PaymentOp {
            asset: usd(),
            amount: 170_000_001,
            destination
        })
    );
}

#[test]
fn batch_payment_can_inherit_transaction_source() {
    let op = native().transfer_operation(other(), "1", None).unwrap();
    assert!(op.source_account.is_none());
    assert_eq!(
        op.body,
        OperationBody::Payment(PaymentOp {
            asset: Asset::Native,
            amount: 10_000_000,
            destination: other().into()
        })
    );
}

#[test]
fn batch_payment_rejects_zero() {
    let failure = native().transfer_operation(other(), "0", None).unwrap_err();
    assert!(failure.is(STAS_006));
}

#[test]
fn sponsored_trustline_preserves_explicit_source() {
    let source = user().public_key().into();
    let op = issued().change_trust_operation("10", Some(source)).unwrap();
    assert_eq!(op.source_account, Some(user().public_key().into()));
    assert_eq!(
        op.body,
        OperationBody::ChangeTrust(ChangeTrustOp {
            line: change_trust_asset(&usd()),
            limit: 100_000_000
        })
    );
}

#[test]
fn batch_trustline_cannot_name_native_xlm() {
    let failure = native().change_trust_operation("0", None).unwrap_err();
    assert!(failure.is(STAS_004));
}

#[test]
fn batch_trustline_rejects_malformed_limit() {
    let failure = issued().change_trust_operation("bad", None).unwrap_err();
    assert!(failure.is(STAS_005));
}
