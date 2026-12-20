use super::*;

#[test]
fn typed_keys_match_base64_oracle() {
    let key: LedgerKey = wire::from_base64(oracle("account")).unwrap();
    assert_eq!(key, LedgerKey::from(keys::account(&id())));
    assert_eq!(key, stellar_colibri::NativeAccount::new(id()).account_key());
}

#[test]
fn contract_instance_raw_xdr() {
    let key: LedgerKey = wire::from_base64(oracle("instance")).unwrap();
    let decoded: LedgerKey = wire::decode(wire::encode(&key).unwrap()).unwrap();
    assert_eq!(
        decoded,
        LedgerKey::from(keys::contract_instance(&contract()))
    );
}

#[test]
fn all_wire_variants_match_expected_encodings() {
    assert_eq!(encoded(keys::account(&id())), oracle("account"));
    assert_eq!(encoded(keys::trustline(&id(), usd())), oracle("trustline"));
    assert_eq!(
        encoded(keys::offer(&id(), i64::MAX).unwrap()),
        oracle("offer")
    );
    assert_eq!(encoded(keys::data(&id(), "note").unwrap()), oracle("data"));
    assert_eq!(
        encoded(keys::claimable_balance(&balance())),
        oracle("balance")
    );
    assert_eq!(encoded(keys::liquidity_pool(&pool())), oracle("pool"));
    assert_eq!(
        encoded(keys::contract_instance(&contract())),
        oracle("instance")
    );
    assert_eq!(
        encoded(keys::contract_data(
            &contract(),
            ScVal::U32(7),
            ContractDataDurability::Temporary
        )),
        oracle("storage")
    );
    assert_eq!(encoded(keys::contract_code(Hash([5; 32]))), oracle("code"));
    assert_eq!(
        encoded(keys::config_setting(ConfigSettingId::ContractComputeV0)),
        oracle("config")
    );
    assert_eq!(
        encoded(keys::ttl(&keys::account(&id()).into()).unwrap()),
        oracle("ttl")
    );
}

#[test]
fn invalid_address_families_are_distinct() {
    assert!(
        keys::parse_account(&oracle("contractId"))
            .unwrap_err()
            .is(LDE_002)
    );
    assert!(
        keys::parse_contract(&oracle("accountId"))
            .unwrap_err()
            .is(LDE_003)
    );
    assert!(keys::parse_pool("X").unwrap_err().is(LDE_005));
}

#[test]
fn binary_names_and_alternative_hash_inputs() {
    assert_eq!(
        keys::data(&id(), [0xff, 1]).unwrap().data_name.0.as_slice(),
        [0xff, 1]
    );
    assert_eq!(
        keys::hash_bytes(&[11; 32]).unwrap(),
        keys::parse_hash(&"0B".repeat(32)).unwrap()
    );
    assert_eq!(keys::parse_account(&oracle("accountId")).unwrap(), id());
    assert_eq!(
        keys::parse_contract(&oracle("contractId")).unwrap(),
        contract()
    );
    assert_eq!(
        keys::parse_balance(&oracle("balanceId")).unwrap(),
        balance()
    );
    assert_eq!(
        keys::parse_pool(&oracle("liquidityPoolId")).unwrap(),
        pool()
    );
    assert_eq!(
        keys::parse_setting("configSettingContractComputeV0").unwrap(),
        ConfigSettingId::ContractComputeV0
    );
}

#[test]
fn invalid_balance_config_and_hash_inputs() {
    assert!(
        keys::parse_balance(&oracle("liquidityPoolId"))
            .unwrap_err()
            .is(LDE_004)
    );
    assert!(keys::parse_setting("unknown").unwrap_err().is(LDE_007));
    assert!(keys::parse_hash("bad").unwrap_err().is(LDE_006));
    assert!(keys::hash_bytes(&[0; 31]).unwrap_err().is(LDE_006));
    assert!(keys::ttl_from_strkey("not a key").unwrap_err().is(LDE_008));
    assert!(keys::ttl_from_hash(&[0; 33]).unwrap_err().is(LDE_008));
}

#[test]
fn offer_id_decimals() {
    assert_eq!(keys::parse_offer_id("00098").unwrap(), 98);
    assert_eq!(
        keys::parse_offer_id("9223372036854775807").unwrap(),
        i64::MAX
    );
}

#[test]
fn negative_offer_rejected() {
    assert!(keys::offer(&id(), -1).unwrap_err().is(LDE_014));
}

#[test]
fn invalid_decimal_offer() {
    assert!(keys::parse_offer_id("3.1").unwrap_err().is(LDE_014));
    assert!(
        keys::parse_offer_id("9223372036854775808")
            .unwrap_err()
            .is(LDE_014)
    );
}

#[test]
fn sdk_hash_matches_expected_encoding() {
    let hash = keys::hash_ledger_key(&keys::account(&id()).into()).unwrap();
    assert_eq!(Sha256Hash(hash.0).to_string().as_str(), oracle("hash"));
    assert_eq!(
        encoded(keys::ttl_from_hash(&hash.0).unwrap()),
        oracle("ttl")
    );
}

#[test]
fn canonical_key_hash_works_from_encoded_input() {
    let key = wire::from_base64(oracle("account")).unwrap();
    assert_eq!(
        keys::ttl_from_strkey(&oracle("hash")).unwrap(),
        keys::ttl(&key).unwrap()
    );
}

#[test]
fn error_ids() {
    assert_eq!(LDE_008.failure().code, "LDE_008");
    assert_eq!(LDE_018.failure().code, "LDE_018");
}

#[test]
fn registered_family() {
    assert_eq!(ErrorCode::lookup("LDE_013"), Some(LDE_013));
}

#[test]
fn accepts_network_configuration() {
    assert!(LedgerEntries::new(&NetworkConfig::testnet()).is_ok());
}

#[tokio::test]
async fn accepts_injected_rpc() {
    let store = Rpc::new([json!({"status":"healthy"})])
        .client()
        .ledger_entries();
    assert_eq!(store.rpc().health().await.unwrap().status, "healthy");
}

#[test]
fn missing_rpc_url() {
    assert!(
        LedgerEntries::new(&NetworkConfig::custom("id"))
            .err()
            .unwrap()
            .is(LDE_001)
    );
}

#[tokio::test]
async fn empty_batch_is_local() {
    let store = read([]);
    assert_eq!(store.get_many(&[]).await.unwrap(), vec![]);
    assert!(!NetworkConfig::custom("id").allow_http());
}

#[tokio::test]
async fn batch_order_nulls_and_repeated_keys() {
    let rpc = Rpc::new([batch([account(id(), 1), code([5; 32], b"hi")])]);
    let service = rpc.client().ledger_entries();
    let account: LedgerKey = keys::account(&id()).into();
    let contract: LedgerKey = keys::contract_code(Hash([5; 32])).into();
    let result = service
        .query_many(&[
            contract.clone(),
            keys::liquidity_pool(&pool()).into(),
            account.clone(),
            contract.clone(),
        ])
        .await
        .unwrap();
    assert_eq!(result.latest_ledger, 23);
    assert_eq!(result.entries[0].as_ref().unwrap().key, contract);
    assert!(result.entries[1].is_none());
    assert_eq!(result.entries[2].as_ref().unwrap().key, account);
    assert_eq!(result.entries[0], result.entries[3]);
    assert_eq!(
        rpc.params(0),
        json!({"keys":[oracle("code"),oracle("pool"),oracle("account")]})
    );
}

#[tokio::test]
async fn missing_required_entry() {
    let err = read([batch([])]).account(&id()).await.unwrap_err();
    assert!(err.is(LDE_009));
    assert_eq!(err.meta.as_ref().unwrap()["data"]["key"], oracle("account"));
}

#[tokio::test]
async fn missing_generic_entry() {
    let value = read([json!({"latestLedger":20})])
        .get(keys::account(&id()))
        .await
        .unwrap();
    assert!(value.is_none());
}

#[tokio::test]
async fn ttl_never_reaches_rpc() {
    let err = read([])
        .get(keys::ttl_from_strkey(&oracle("hash")).unwrap())
        .await
        .unwrap_err();
    assert!(err.is(LDE_012));
}

#[tokio::test]
async fn rejects_malformed_entry_xdr() {
    let invalid = json!({"latestLedger":12,"entries":[{"key":oracle("account"),"xdr":"?"}]});
    let err = read([invalid]).account(&id()).await.unwrap_err();
    assert!(err.is(HLP_XDR_09));
}

#[tokio::test]
async fn rejects_malformed_key_xdr() {
    let invalid = json!({"latestLedger":12,"entries":[{"key":"?","xdr":"?"}]});
    let err = read([invalid]).account(&id()).await.unwrap_err();
    assert!(err.is(HLP_XDR_09));
}

#[tokio::test]
async fn rejects_wrong_ledger_value() {
    let mut wrong = raw(account(id(), 1));
    wrong["key"] = oracle("pool").into();
    let err = read([json!({"latestLedger":12,"entries":[wrong]})])
        .account(&id())
        .await
        .unwrap_err();
    assert!(err.is(LDE_010));
}

#[tokio::test]
async fn rejects_duplicate_key_response() {
    let err = read([batch([account(id(), 1), account(id(), 1)])])
        .account(&id())
        .await
        .unwrap_err();
    assert!(err.is(LDE_010));
}

#[tokio::test]
async fn rejects_unsolicited_record() {
    let err = read([batch([account(account_id([5; 32]), 1)])])
        .account(&id())
        .await
        .unwrap_err();
    assert!(err.is(LDE_010));
}

#[tokio::test]
async fn rejects_deep_ledger_keys() {
    let err = read([]).get(deep_key()).await.unwrap_err();
    assert!(err.is(HLP_XDR_09));
}

#[tokio::test]
async fn reports_bad_rpc_shape() {
    assert!(
        read([json!({})])
            .account(&id())
            .await
            .unwrap_err()
            .is(stellar_colibri::rpc::PROTOCOL)
    );
}

#[tokio::test]
async fn invalid_data_key() {
    assert!(
        read([])
            .data(&id(), "x".repeat(65))
            .await
            .unwrap_err()
            .is(HLP_XDR_09)
    );
}

#[tokio::test]
async fn invalid_offer_key() {
    assert!(read([]).offer(&id(), -1).await.unwrap_err().is(LDE_014));
}
