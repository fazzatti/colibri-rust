use super::*;
use parser::operation_body;
use stellar_colibri::asset::canonical;
fn sample(ledger: &'static Ledger, kind: OperationType) -> LedgerOperation<'static> {
    ledger
        .transactions()
        .unwrap()
        .into_iter()
        .flat_map(|t| t.operations().unwrap())
        .find(|op| op.operation_type() == kind)
        .unwrap()
}
fn payment() -> Operation {
    operation(OperationBody::Payment(PaymentOp {
        destination: user().into(),
        asset: Asset::Native,
        amount: 12_345_678,
    }))
}

#[test]
fn valid_index() {
    let t = first();
    assert_eq!(t.get_operation(0).unwrap().unwrap().index, 0)
}

#[test]
fn valid_type() {
    let op = payment();
    let v = LedgerOperation::from_xdr(first(), &op, 0).unwrap();
    assert_eq!(v.operation_type(), OperationType::Payment);
    assert_eq!(parser::operation_type(1).unwrap(), v.operation_type())
}

#[test]
fn inherited_source() {
    let op = payment();
    let v = LedgerOperation::from_xdr(first(), &op, 0).unwrap();
    assert_eq!(
        v.source_account().unwrap(),
        first().source_account().unwrap()
    )
}

#[test]
fn body() {
    let op = payment();
    let v = LedgerOperation::from_xdr(first(), &op, 0).unwrap();
    assert_eq!(
        v.body().unwrap(),
        json!({"asset":"native","amount":"12345678","destination":user().to_string()})
    )
}

#[test]
fn passive_sell() {
    let op = OperationBody::CreatePassiveSellOffer(CreatePassiveSellOfferOp {
        amount: 44,
        price: Price { n: 1, d: 2 },
        ..Default::default()
    });
    let body = operation_body(&op).unwrap();
    assert_eq!(body["amount"], "44");
    assert_eq!(body["price"], json!({"n":1,"d":2}))
}

#[test]
fn options() {
    let op = OperationBody::SetOptions(SetOptionsOp {
        home_domain: Some(String32("demo.example".try_into().unwrap())),
        set_flags: Some(1),
        ..Default::default()
    });
    assert_eq!(
        operation_body(&op).unwrap(),
        json!({"homeDomain":"demo.example","setFlags":1})
    )
}

#[test]
fn options_with_signer() {
    let op = OperationBody::SetOptions(SetOptionsOp {
        inflation_dest: Some(user()),
        signer: Some(Signer {
            key: SignerKey::Ed25519(Uint256([5; 32])),
            weight: 2,
        }),
        ..Default::default()
    });
    assert_eq!(
        operation_body(&op).unwrap(),
        json!({"inflationDest":user().to_string(),"signer":{"key":"05".repeat(32),"weight":2}})
    )
}

#[test]
fn payload_signer() {
    let key = SignerKeyEd25519SignedPayload {
        ed25519: Uint256([3; 32]),
        payload: vec![1, 2, 3].try_into().unwrap(),
    };
    let op = OperationBody::SetOptions(SetOptionsOp {
        signer: Some(Signer {
            key: SignerKey::Ed25519SignedPayload(key.clone()),
            weight: 1,
        }),
        ..Default::default()
    });
    assert_eq!(
        operation_body(&op).unwrap()["signer"]["key"],
        hex::encode(wire::encode(&key).unwrap())
    )
}

#[test]
fn allow_trust() {
    let op = OperationBody::AllowTrust(AllowTrustOp {
        trustor: user(),
        asset: AssetCode::CreditAlphanum4(AssetCode4(*b"USDC")),
        authorize: 1,
    });
    assert_eq!(
        operation_body(&op).unwrap(),
        json!({"trustor":user().to_string(),"asset":"assetTypeCreditAlphanum4","authorize":1})
    )
}

#[test]
fn allow_long_asset() {
    let op = OperationBody::AllowTrust(AllowTrustOp {
        trustor: user(),
        asset: AssetCode::CreditAlphanum12(AssetCode12(*b"COLIBRITOKEN")),
        authorize: 0,
    });
    assert_eq!(
        operation_body(&op).unwrap()["asset"],
        "assetTypeCreditAlphanum12"
    )
}

#[test]
fn merge() {
    assert_eq!(
        operation_body(&OperationBody::AccountMerge(user().into())).unwrap()["destination"],
        user().to_string()
    )
}

#[test]
fn inflation() {
    assert_eq!(
        operation_body(&OperationBody::Inflation).unwrap(),
        json!({})
    )
}

#[test]
fn data() {
    let op = OperationBody::ManageData(ManageDataOp {
        data_name: String64("code".try_into().unwrap()),
        data_value: Some(DataValue(vec![0, 4, 255].try_into().unwrap())),
    });
    assert_eq!(
        operation_body(&op).unwrap(),
        json!({"dataName":"code","dataValue":"0004ff"})
    )
}

#[test]
fn delete_data() {
    let op = OperationBody::ManageData(ManageDataOp {
        data_name: String64("old".try_into().unwrap()),
        data_value: None,
    });
    assert_eq!(
        operation_body(&op).unwrap(),
        json!({"dataName":"old","dataValue":null})
    )
}

#[test]
fn bump() {
    let op = OperationBody::BumpSequence(BumpSequenceOp {
        bump_to: SequenceNumber(i64::MAX),
    });
    assert_eq!(operation_body(&op).unwrap()["bumpTo"], i64::MAX.to_string())
}

#[test]
fn create_balance() {
    let c = Claimant::ClaimantTypeV0(ClaimantV0 {
        destination: user(),
        predicate: ClaimPredicate::Unconditional,
    });
    let op = OperationBody::CreateClaimableBalance(CreateClaimableBalanceOp {
        asset: Asset::Native,
        amount: 90,
        claimants: vec![c].try_into().unwrap(),
    });
    let v = operation_body(&op).unwrap();
    assert_eq!(v["claimants"][0]["destination"], user().to_string());
    assert_eq!(v["amount"], "90");
    assert_eq!(
        v["claimants"][0]["predicate"],
        json!(ClaimPredicate::Unconditional)
    )
}

#[test]
fn claim() {
    let op = OperationBody::ClaimClaimableBalance(ClaimClaimableBalanceOp {
        balance_id: ClaimableBalanceId::ClaimableBalanceIdTypeV0(Hash([5; 32])),
    });
    assert_eq!(operation_body(&op).unwrap()["balanceId"], "05".repeat(32))
}

#[test]
fn sponsor() {
    let op = OperationBody::BeginSponsoringFutureReserves(BeginSponsoringFutureReservesOp {
        sponsored_id: user(),
    });
    assert_eq!(
        operation_body(&op).unwrap()["sponsoredId"],
        user().to_string()
    )
}

#[test]
fn end() {
    assert_eq!(
        operation_body(&OperationBody::EndSponsoringFutureReserves).unwrap(),
        json!({})
    )
}

#[test]
fn revoke_ledger() {
    let key = LedgerKey::Account(LedgerKeyAccount { account_id: user() });
    let op = OperationBody::RevokeSponsorship(RevokeSponsorshipOp::LedgerEntry(key.clone()));
    assert_eq!(
        operation_body(&op).unwrap(),
        json!({"type":"ledgerEntry","ledgerKey":key})
    )
}

#[test]
fn revoke_signer() {
    let signer = RevokeSponsorshipOpSigner::default();
    let op = OperationBody::RevokeSponsorship(RevokeSponsorshipOp::Signer(signer.clone()));
    assert_eq!(
        operation_body(&op).unwrap(),
        json!({"type":"signer","signer":signer})
    )
}

#[test]
fn clawback() {
    let op = OperationBody::Clawback(ClawbackOp {
        asset: Asset::Native,
        from: user().into(),
        amount: 100,
    });
    assert_eq!(
        operation_body(&op).unwrap(),
        json!({"asset":"native","from":user().to_string(),"amount":"100"})
    )
}

#[test]
fn clawback_claim() {
    let op = OperationBody::ClawbackClaimableBalance(ClawbackClaimableBalanceOp {
        balance_id: ClaimableBalanceId::ClaimableBalanceIdTypeV0(Hash([1; 32])),
    });
    assert_eq!(operation_body(&op).unwrap()["balanceId"], "01".repeat(32))
}

#[test]
fn flags() {
    let op = OperationBody::SetTrustLineFlags(SetTrustLineFlagsOp {
        trustor: user(),
        asset: Asset::Native,
        clear_flags: 1,
        set_flags: 2,
    });
    let v = operation_body(&op).unwrap();
    assert_eq!(v["setFlags"], 2);
    assert_eq!(v["clearFlags"], 1)
}

#[test]
fn deposit() {
    let op = OperationBody::LiquidityPoolDeposit(LiquidityPoolDepositOp {
        liquidity_pool_id: PoolId(Hash([4; 32])),
        max_amount_a: 1,
        max_amount_b: 2,
        min_price: Price { n: 1, d: 2 },
        max_price: Price { n: 2, d: 1 },
    });
    assert_eq!(
        operation_body(&op).unwrap(),
        json!({"liquidityPoolId":"04".repeat(32),"maxAmountA":"1","maxAmountB":"2","minPrice":{"n":1,"d":2},"maxPrice":{"n":2,"d":1}})
    )
}

#[test]
fn withdraw() {
    let op = OperationBody::LiquidityPoolWithdraw(LiquidityPoolWithdrawOp {
        liquidity_pool_id: PoolId(Hash([5; 32])),
        amount: 3,
        min_amount_a: 1,
        min_amount_b: 2,
    });
    assert_eq!(
        operation_body(&op).unwrap(),
        json!({"liquidityPoolId":"05".repeat(32),"amount":"3","minAmountA":"1","minAmountB":"2"})
    )
}

#[test]
fn extend() {
    let op = OperationBody::ExtendFootprintTtl(ExtendFootprintTtlOp {
        extend_to: 150,
        ext: ExtensionPoint::V0,
    });
    assert_eq!(operation_body(&op).unwrap()["extendTo"], 150)
}

#[test]
fn restore() {
    assert_eq!(
        operation_body(&OperationBody::RestoreFootprint(Default::default())).unwrap(),
        json!({})
    )
}

#[test]
fn unknown() {
    assert!(parser::operation_type(i32::MAX).unwrap_err().is(LDP_007))
}

#[test]
fn explicit_source() {
    let raw = Operation {
        source_account: Some(user().into()),
        ..payment()
    };
    let op = LedgerOperation::from_xdr(first(), &raw, 3).unwrap();
    assert_eq!(op.source_account().unwrap(), user().into())
}

#[test]
fn parent() {
    let raw = payment();
    let op = LedgerOperation::from_xdr(first(), &raw, 3).unwrap();
    assert_eq!(op.parent_transaction().hash(), first().hash())
}

#[test]
fn json() {
    let raw = payment();
    let op = LedgerOperation::from_xdr(first(), &raw, 3).unwrap();
    assert_eq!(
        op.to_json().unwrap(),
        json!({"index":3,"type":"payment","sourceAccount":first().source_account().unwrap().to_string(),"body":op.body().unwrap()})
    )
}

#[test]
fn index() {
    assert!(
        LedgerOperation::from_xdr(first(), &payment(), -5)
            .unwrap_err()
            .is(LDP_006)
    )
}

#[test]
fn create_account_on_mainnet() {
    let op = sample(&A, OperationType::CreateAccount);
    let OperationBody::CreateAccount(v) = &op.to_operation().body else {
        panic!()
    };
    assert_eq!(
        op.body().unwrap()["startingBalance"],
        v.starting_balance.to_string()
    )
}

#[test]
fn payment_on_mainnet() {
    let op = sample(&A, OperationType::Payment);
    let OperationBody::Payment(v) = &op.to_operation().body else {
        panic!()
    };
    assert_eq!(op.body().unwrap()["asset"], canonical(&v.asset))
}

#[test]
fn strict_send_on_mainnet() {
    let op = sample(&B, OperationType::PathPaymentStrictSend);
    let OperationBody::PathPaymentStrictSend(v) = &op.to_operation().body else {
        panic!()
    };
    assert_eq!(op.body().unwrap()["destMin"], v.dest_min.to_string())
}

#[test]
fn sell_on_mainnet() {
    let op = sample(&C, OperationType::ManageSellOffer);
    let OperationBody::ManageSellOffer(v) = &op.to_operation().body else {
        panic!()
    };
    assert_eq!(op.body().unwrap()["offerId"], v.offer_id.to_string())
}

#[test]
fn buy_on_mainnet() {
    let op = sample(&B, OperationType::ManageBuyOffer);
    let OperationBody::ManageBuyOffer(v) = &op.to_operation().body else {
        panic!()
    };
    assert_eq!(op.body().unwrap()["buyAmount"], v.buy_amount.to_string())
}

#[test]
fn trust_on_mainnet() {
    let op = sample(&C, OperationType::ChangeTrust);
    let OperationBody::ChangeTrust(v) = &op.to_operation().body else {
        panic!()
    };
    assert_eq!(op.body().unwrap()["limit"], v.limit.to_string())
}

#[test]
fn invocation_on_mainnet() {
    let op = sample(&C, OperationType::InvokeHostFunction);
    let OperationBody::InvokeHostFunction(v) = &op.to_operation().body else {
        panic!()
    };
    assert_eq!(
        op.body().unwrap(),
        json!({"hostFunction":v.host_function,"auth":v.auth})
    )
}

#[test]
fn fixture_discriminators() {
    let types = C
        .transactions()
        .unwrap()
        .into_iter()
        .flat_map(|t| t.operations().unwrap())
        .map(|op| op.to_json().unwrap()["type"].as_str().unwrap().to_owned())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(json!(types), EXPECTED["60661500"]["types"])
}

#[test]
fn exact_decimal_view() {
    let raw = payment();
    let op = LedgerOperation::from_xdr(first(), &raw, 3).unwrap();
    assert_eq!(op.to_operation(), &raw);
    assert_eq!(op.body().unwrap()["amount"], "12345678");
    assert_eq!(op.decimal_body().unwrap()["amount"], "1.2345678");
    assert_eq!(
        parser::decode_operation(&wire::encode(&raw).unwrap(), 3).unwrap(),
        raw
    )
}

#[test]
fn invalid_bytes() {
    let e = parser::decode_operation(&[1, 2, 3], 3).unwrap_err();
    assert!(e.is(LDP_010));
    assert_eq!(e.data().unwrap()["index"], 3);
    assert!(std::error::Error::source(&e).is_some())
}

#[test]
fn negative_amount_xdr() {
    let raw = operation(OperationBody::Payment(PaymentOp {
        amount: i64::MIN,
        ..Default::default()
    }));
    let op = LedgerOperation::from_xdr(first(), &raw, 0).unwrap();
    assert_eq!(
        op.decimal_body().unwrap()["amount"],
        "-922337203685.4775808"
    )
}

#[test]
fn no_operation_source() {
    let row = detached();
    let t = LedgerTransaction::from_meta(&A, &row, 0).unwrap();
    let raw = payment();
    let op = LedgerOperation::from_xdr(t, &raw, 0).unwrap();
    assert!(op.to_json().unwrap_err().is(LDP_008))
}
#[test]
fn hashx_signer() {
    let op = OperationBody::SetOptions(SetOptionsOp {
        signer: Some(Signer {
            key: SignerKey::HashX(Uint256([6; 32])),
            weight: 2,
        }),
        ..Default::default()
    });
    assert_eq!(
        operation_body(&op).unwrap()["signer"]["key"],
        "06".repeat(32)
    )
}

#[test]
fn preauthorized_signer() {
    let op = OperationBody::SetOptions(SetOptionsOp {
        signer: Some(Signer {
            key: SignerKey::PreAuthTx(Uint256([7; 32])),
            weight: 2,
        }),
        ..Default::default()
    });
    assert_eq!(
        operation_body(&op).unwrap()["signer"]["key"],
        "07".repeat(32)
    )
}
