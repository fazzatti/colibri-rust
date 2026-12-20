use super::*;
fn claim(predicate: ClaimPredicate) -> ClaimableBalanceEntry {
    ClaimableBalanceEntry {
        balance_id: balance(),
        claimants: vec![Claimant::ClaimantTypeV0(ClaimantV0 {
            destination: id(),
            predicate,
        })]
        .try_into()
        .unwrap(),
        amount: 44,
        ..Default::default()
    }
}

#[tokio::test]
async fn account_signer_variants() {
    let a = AccountEntry {
        account_id: id(),
        signers: vec![
            Signer {
                weight: 1,
                key: SignerKey::HashX(Uint256([1; 32])),
            },
            Signer {
                weight: 2,
                key: SignerKey::PreAuthTx(Uint256([2; 32])),
            },
            Signer {
                weight: 3,
                key: SignerKey::Ed25519SignedPayload(SignerKeyEd25519SignedPayload {
                    ed25519: Uint256([3; 32]),
                    payload: vec![1, 2].try_into().unwrap(),
                }),
            },
        ]
        .try_into()
        .unwrap(),
        ..Default::default()
    };
    let e = read([batch([LedgerEntryData::Account(a.clone())])])
        .account(&id())
        .await
        .unwrap();
    assert_eq!(e.signers, a.signers);
    assert_eq!(e.inflation_dest, None);
    assert!(e.liabilities().is_none());
}

#[tokio::test]
async fn recursive_claim_predicates() {
    use ClaimPredicate::*;
    let before = BeforeRelativeTime(60);
    let after = Not(Some(Box::new(BeforeAbsoluteTime(30))));
    let predicate = Or(
        vec![And(vec![before, after].try_into().unwrap()), Unconditional]
            .try_into()
            .unwrap(),
    );
    let c = claim(predicate);
    let e = read([batch([LedgerEntryData::ClaimableBalance(c.clone())])])
        .claimable_balance(&balance())
        .await
        .unwrap();
    assert_eq!(e.claimants, c.claimants);
    assert!(!e.clawback_enabled());
}

#[tokio::test]
async fn nullable_negation() {
    let c = claim(ClaimPredicate::Not(None));
    let e = read([batch([LedgerEntryData::ClaimableBalance(c.clone())])])
        .claimable_balance(&balance())
        .await
        .unwrap();
    assert_eq!(e.claimants, c.claimants);
}

#[tokio::test]
async fn account_and_contract_fallbacks() {
    let line = TrustLineEntry {
        account_id: id(),
        asset: usd(),
        ..Default::default()
    };
    let db = read([
        batch([LedgerEntryData::Trustline(line)]),
        batch([code([0; 32], b"wasm")]),
        batch([instance(&contract(), ContractExecutable::StellarAsset)]),
        batch([LedgerEntryData::ConfigSetting(
            ConfigSettingEntry::ContractMaxSizeBytes(1024),
        )]),
    ]);
    assert!(
        db.trustline(&id(), usd())
            .await
            .unwrap()
            .liabilities()
            .is_none()
    );
    assert!(
        db.contract_code(Hash([0; 32]))
            .await
            .unwrap()
            .cost_inputs()
            .is_none()
    );
    assert_eq!(
        db.contract_instance(&contract())
            .await
            .unwrap()
            .storage()
            .unwrap(),
        Parsed::Record(Default::default())
    );
    assert_eq!(
        db.config_setting(ConfigSettingId::ContractMaxSizeBytes)
            .await
            .unwrap()
            .value,
        ConfigSettingEntry::ContractMaxSizeBytes(1024)
    );
}

#[test]
fn detects_ttl_key() {
    let key = keys::ttl_from_hash(&[0; 32]).unwrap();
    assert!(matches!(LedgerKey::from(key), LedgerKey::Ttl(_)));
}

#[test]
fn wrong_typed_decoders() {
    let a = account(id(), 0);
    assert!(
        LedgerKeyAccount::extract(code([1; 32], b""))
            .unwrap_err()
            .is(LDE_010)
    );
    assert!(
        LedgerKeyTrustLine::extract(a.clone())
            .unwrap_err()
            .is(LDE_010)
    );
    assert!(
        LedgerKeyClaimableBalance::extract(a.clone())
            .unwrap_err()
            .is(LDE_010)
    );
    assert!(LedgerKeyOffer::extract(a.clone()).unwrap_err().is(LDE_010));
    assert!(LedgerKeyData::extract(a.clone()).unwrap_err().is(LDE_010));
    assert!(
        LedgerKeyLiquidityPool::extract(a.clone())
            .unwrap_err()
            .is(LDE_010)
    );
    assert!(
        LedgerKeyContractData::extract(a.clone())
            .unwrap_err()
            .is(LDE_010)
    );
    assert!(
        LedgerKeyContractCode::extract(a.clone())
            .unwrap_err()
            .is(LDE_010)
    );
    assert!(
        LedgerKeyConfigSetting::extract(a.clone())
            .unwrap_err()
            .is(LDE_010)
    );
    assert!(LedgerKeyTtl::extract(a).unwrap_err().is(LDE_010));
}

#[tokio::test]
async fn account_thresholds_flags_liabilities() {
    let a = AccountEntry {
        account_id: id(),
        flags: 11,
        thresholds: Thresholds([7, 1, 4, 11]),
        balance: 99,
        seq_num: SequenceNumber(21),
        ext: AccountEntryExt::V1(AccountEntryExtensionV1 {
            liabilities: Liabilities {
                buying: 12,
                selling: 30,
            },
            ..Default::default()
        }),
        ..Default::default()
    };
    let e = read([batch([LedgerEntryData::Account(a)])])
        .account(&id())
        .await
        .unwrap();
    assert_eq!(e.balance, 99);
    assert_eq!(e.seq_num.0, 21);
    assert_eq!(
        e.thresholds(),
        AccountThresholds {
            master_weight: 7,
            low: 1,
            medium: 4,
            high: 11
        }
    );
    assert_eq!(
        e.flags(),
        AccountFlagsView {
            value: 11,
            auth_required: true,
            auth_revocable: true,
            auth_immutable: false,
            auth_clawback_enabled: true
        }
    );
    assert_eq!(e.liabilities().unwrap().buying, 12);
    assert_eq!(e.observation.last_modified_ledger_seq, Some(11));
}

#[tokio::test]
async fn trustline_limits_and_liabilities() {
    let line = TrustLineEntry {
        account_id: id(),
        asset: usd(),
        limit: 1000,
        flags: 6,
        ext: TrustLineEntryExt::V1(TrustLineEntryV1 {
            liabilities: Liabilities {
                buying: 13,
                selling: 2,
            },
            ..Default::default()
        }),
        ..Default::default()
    };
    let e = read([batch([LedgerEntryData::Trustline(line)])])
        .trustline(&id(), usd())
        .await
        .unwrap();
    assert_eq!(
        e.flags(),
        TrustlineFlagsView {
            value: 6,
            authorized: false,
            authorized_to_maintain_liabilities: true,
            clawback_enabled: true
        }
    );
    assert_eq!(e.limit, 1000);
    assert_eq!(e.liabilities().unwrap().selling, 2);
}

#[tokio::test]
async fn offer_price_and_passive_flag() {
    let offer = OfferEntry {
        seller_id: id(),
        offer_id: 19,
        amount: 321,
        price: Price { n: 2, d: 3 },
        flags: 1,
        ..Default::default()
    };
    let e = read([batch([LedgerEntryData::Offer(offer)])])
        .offer(&id(), 19)
        .await
        .unwrap();
    assert_eq!(e.amount, 321);
    assert_eq!(e.price.n, 2);
    assert!(e.passive());
}

#[tokio::test]
async fn binary_data_entry() {
    let name = "note".to_owned();
    let data = DataEntry {
        account_id: id(),
        data_name: keys::data(&id(), &name).unwrap().data_name,
        data_value: DataValue(vec![0, 255].try_into().unwrap()),
        ..Default::default()
    };
    let e = read([batch([LedgerEntryData::Data(data)])])
        .data(&id(), name)
        .await
        .unwrap();
    assert_eq!(e.data_value.0.as_slice(), [0, 255]);
}

#[tokio::test]
async fn claimable_flags() {
    let mut c = claim(ClaimPredicate::Unconditional);
    c.ext = ClaimableBalanceEntryExt::V1(ClaimableBalanceEntryExtensionV1 {
        flags: 1,
        ..Default::default()
    });
    let e = read([batch([LedgerEntryData::ClaimableBalance(c)])])
        .claimable_balance(&balance())
        .await
        .unwrap();
    assert_eq!(e.amount, 44);
    assert!(e.clawback_enabled());
}

#[tokio::test]
async fn liquidity_pool_reserves() {
    let lp = LiquidityPoolEntry {
        liquidity_pool_id: pool(),
        body: LiquidityPoolEntryBody::LiquidityPoolConstantProduct(
            LiquidityPoolEntryConstantProduct {
                reserve_a: 31,
                reserve_b: 87,
                total_pool_shares: 50,
                ..Default::default()
            },
        ),
    };
    let e = read([batch([LedgerEntryData::LiquidityPool(lp)])])
        .liquidity_pool(&pool())
        .await
        .unwrap();
    let LiquidityPoolEntryBody::LiquidityPoolConstantProduct(details) = e.value.body;
    assert_eq!(
        (
            details.reserve_a,
            details.reserve_b,
            details.total_pool_shares
        ),
        (31, 87, 50)
    );
}

#[tokio::test]
async fn contract_data_raw_and_parsed() {
    let k = values::symbol("config").unwrap();
    let v = values::vector(vec![ScVal::Bool(true)]).unwrap();
    let db = read([batch([contract_data(&contract(), k.clone(), v.clone())])]);
    let e = db
        .contract_data(&contract(), k, ContractDataDurability::Persistent)
        .await
        .unwrap();
    assert_eq!(e.val, v);
    assert_eq!(e.parsed_key(), Parsed::Text("config".into()));
    assert_eq!(e.parsed_value(), Parsed::List(vec![Parsed::Bool(true)]));
    assert!(e.instance().unwrap_err().is(LDE_010));
    assert_eq!(e.observation.live_until_ledger_seq, Some(211));
}

#[tokio::test]
async fn instance_and_storage() {
    let value = ScVal::ContractInstance(ScContractInstance {
        executable: ContractExecutable::StellarAsset,
        storage: Some(ScMap(
            vec![ScMapEntry {
                key: values::symbol("x").unwrap(),
                val: ScVal::Bool(true),
            }]
            .try_into()
            .unwrap(),
        )),
    });
    let db = read([batch([contract_data(
        &contract(),
        ScVal::LedgerKeyContractInstance,
        value,
    )])]);
    let e = db.contract_instance(&contract()).await.unwrap();
    assert_eq!(
        e.instance().unwrap().executable,
        ContractExecutable::StellarAsset
    );
    assert_eq!(e.storage().unwrap().get("x"), Some(&Parsed::Bool(true)));
}

#[tokio::test]
async fn contract_code_and_cost_inputs() {
    let c = ContractCodeEntry {
        hash: Hash([1; 32]),
        code: vec![0, 97, 115, 109].try_into().unwrap(),
        ext: ContractCodeEntryExt::V1(ContractCodeEntryV1 {
            cost_inputs: ContractCodeCostInputs {
                n_functions: 3,
                ..Default::default()
            },
            ..Default::default()
        }),
    };
    let e = read([batch([LedgerEntryData::ContractCode(c)])])
        .contract_code(Hash([1; 32]))
        .await
        .unwrap();
    assert_eq!(e.code.as_slice(), [0, 97, 115, 109]);
    assert_eq!(e.cost_inputs().unwrap().n_functions, 3);
}

#[tokio::test]
async fn config_setting_value() {
    let setting = ConfigSettingEntry::ContractComputeV0(ConfigSettingContractComputeV0 {
        tx_max_instructions: 47,
        ..Default::default()
    });
    let result = read([batch([LedgerEntryData::ConfigSetting(setting.clone())])])
        .config_setting(ConfigSettingId::ContractComputeV0)
        .await
        .unwrap();
    assert_eq!(result.value, setting);
}

#[test]
fn local_ttl_entry() {
    let data = LedgerEntryData::Ttl(TtlEntry {
        key_hash: Hash([7; 32]),
        live_until_ledger_seq: 983,
    });
    let entry = Entry::decode(
        data.to_key(),
        data,
        Observation {
            observed_at_ledger: 42,
            last_modified_ledger_seq: None,
            live_until_ledger_seq: None,
        },
    )
    .unwrap();
    assert_eq!(
        entry
            .try_map(LedgerKeyTtl::extract)
            .unwrap()
            .live_until_ledger_seq,
        983
    );
}

#[tokio::test]
async fn auth_required_does_not_grant_clawback() {
    let a = AccountEntry {
        account_id: id(),
        flags: 1,
        ..Default::default()
    };
    let account = read([batch([LedgerEntryData::Account(a)])])
        .account(&id())
        .await
        .unwrap();
    let flags = account.flags();
    assert!(flags.auth_required);
    assert!(!flags.auth_clawback_enabled);
}
