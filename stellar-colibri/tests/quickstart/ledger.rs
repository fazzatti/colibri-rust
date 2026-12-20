use super::*;
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn config_entry() -> TestResult {
    let c = client();
    let value = c
        .ledger_entries()
        .config_setting(ConfigSettingId::ContractMaxSizeBytes)
        .await?
        .value;
    let ConfigSettingEntry::ContractMaxSizeBytes(size) = value else {
        panic!()
    };
    assert!(size > 0);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn unsupported_ttl_query() -> TestResult {
    let key = keys::contract_instance(&ContractId(Hash([3; 32])));
    let ttl = keys::ttl(&key.into())?;
    let err = client().ledger_entries().get(ttl).await.unwrap_err();
    assert!(err.is(LDE_012));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn resource_settings() -> TestResult {
    let c = client();
    let settings = stellar_colibri::resources::get_network_resource_settings(c.rpc()).await?;
    assert_eq!(settings.network_passphrase, c.passphrase());
    assert!(settings.limits.instructions > 0);
    assert!(settings.fees.per_disk_read_kb > 0);
    assert!(settings.latest_ledger > 0);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn account_data_and_trustline() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let issuer = funded(&c).await?;
    let credit = AlphaNum12 {
        asset_code: AssetCode12(*b"LEDGER\0\0\0\0\0\0"),
        issuer: issuer.public_key(),
    };
    let trust = op(OperationBody::ChangeTrust(ChangeTrustOp {
        line: ChangeTrustAsset::CreditAlphanum12(credit.clone()),
        limit: i64::MAX,
    }));
    c.classic(TransactionConfig::signed_by(&user).operations([trust, data("profile")]))
        .await?;
    let ledger = c.ledger_entries();
    assert_eq!(
        ledger.account(&user.public_key()).await?.account_id,
        user.public_key()
    );
    let line = ledger
        .trustline(&user.public_key(), TrustLineAsset::CreditAlphanum12(credit))
        .await?;
    assert_eq!(line.account_id, user.public_key());
    assert_eq!(line.limit, i64::MAX);
    assert_eq!(
        ledger
            .data(&user.public_key(), "profile")
            .await?
            .data_value
            .0
            .as_slice(),
        b"confirmed"
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn contract_code_and_instance() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let contract = deploy(&c, &user, HARNESS, Default::default()).await?;
    let ledger = c.ledger_entries();
    let instance = ledger.contract_instance(contract.id()?).await?;
    let code = ledger.contract_code_for(contract.id()?).await?;
    assert_eq!(
        instance.instance()?.executable,
        ContractExecutable::Wasm(code.hash.clone())
    );
    assert_eq!(code.code.as_slice(), HARNESS);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn ordered_batch() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    c.classic(TransactionConfig::signed_by(&user).operation(data("batch")))
        .await?;
    let contract = deploy(&c, &user, HARNESS, Default::default()).await?;
    let read = c
        .ledger_entries()
        .get_many(&[
            keys::account(&user.public_key()).into(),
            keys::data(&user.public_key(), "batch")?.into(),
            keys::contract_instance(contract.id()?).into(),
            keys::config_setting(ConfigSettingId::ContractMaxSizeBytes).into(),
        ])
        .await?;
    assert!(matches!(
        read[0].as_ref().unwrap().value,
        LedgerEntryData::Account(_)
    ));
    assert!(matches!(
        read[1].as_ref().unwrap().value,
        LedgerEntryData::Data(_)
    ));
    assert!(matches!(
        read[2].as_ref().unwrap().value,
        LedgerEntryData::ContractData(_)
    ));
    assert!(matches!(
        read[3].as_ref().unwrap().value,
        LedgerEntryData::ConfigSetting(_)
    ));
    Ok(())
}
