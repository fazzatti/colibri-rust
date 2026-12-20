use super::*;
fn identity() -> Value {
    json!({"passphrase":TESTNET,"protocolVersion":27})
}
fn compute(max: i64, rate: i64) -> LedgerEntryData {
    LedgerEntryData::ConfigSetting(ConfigSettingEntry::ContractComputeV0(
        ConfigSettingContractComputeV0 {
            tx_max_instructions: max,
            fee_rate_per_instructions_increment: rate,
            tx_memory_limit: 40_000_000,
            ..Default::default()
        },
    ))
}
fn storage(rate: i64) -> LedgerEntryData {
    LedgerEntryData::ConfigSetting(ConfigSettingEntry::ContractLedgerCostV0(
        ConfigSettingContractLedgerCostV0 {
            fee_disk_read1_kb: rate,
            tx_max_disk_read_bytes: 100_000,
            tx_max_write_bytes: 100_000,
            ..Default::default()
        },
    ))
}
fn extension(rate: i64) -> LedgerEntryData {
    LedgerEntryData::ConfigSetting(ConfigSettingEntry::ContractLedgerCostExtV0(
        ConfigSettingContractLedgerCostExtV0 {
            tx_max_footprint_entries: 100,
            fee_write1_kb: rate,
        },
    ))
}

#[tokio::test]
async fn one_batch_ordered_by_key_preserves_provenance() {
    let mut response = batch([extension(1000), compute(100_000_000, 100), storage(10)]);
    response["latestLedger"] = 102.into();
    let rpc = Rpc::new([identity(), response]);
    let result = get_network_resource_settings(&rpc.rpc()).await.unwrap();
    assert_eq!(result, settings());
    assert_eq!(rpc.called(), ["getNetwork", "getLedgerEntries"]);
    assert_eq!(rpc.params(1)["keys"].as_array().unwrap().len(), 3);
}

#[tokio::test]
async fn missing_compute() {
    let rpc = Rpc::new([identity(), batch([storage(1), extension(2)])]);
    assert!(
        get_network_resource_settings(&rpc.rpc())
            .await
            .unwrap_err()
            .is(RES_006)
    );
}

#[tokio::test]
async fn missing_costs() {
    let rpc = Rpc::new([identity(), batch([compute(14, 2), extension(2)])]);
    assert!(
        get_network_resource_settings(&rpc.rpc())
            .await
            .unwrap_err()
            .is(RES_006)
    );
}

#[tokio::test]
async fn missing_extended_costs() {
    let rpc = Rpc::new([identity(), batch([compute(14, 2), storage(1)])]);
    assert!(
        get_network_resource_settings(&rpc.rpc())
            .await
            .unwrap_err()
            .is(RES_006)
    );
}

#[tokio::test]
async fn duplicate_settings() {
    let rpc = Rpc::new([
        identity(),
        batch([compute(14, 2), compute(14, 2), storage(1), extension(2)]),
    ]);
    assert!(
        get_network_resource_settings(&rpc.rpc())
            .await
            .unwrap_err()
            .is(RES_006)
    );
}

#[tokio::test]
async fn old_protocol() {
    let rpc = Rpc::new([
        json!({"passphrase":TESTNET,"protocolVersion":22}),
        batch([compute(14, 2), storage(1), extension(2)]),
    ]);
    assert!(
        get_network_resource_settings(&rpc.rpc())
            .await
            .unwrap_err()
            .is(RES_006)
    );
}

#[tokio::test]
async fn negative_instructions() {
    let rpc = Rpc::new([
        identity(),
        batch([compute(-1, 2), storage(1), extension(2)]),
    ]);
    assert!(
        get_network_resource_settings(&rpc.rpc())
            .await
            .unwrap_err()
            .is(RES_006)
    );
}

#[tokio::test]
async fn negative_instruction_rate() {
    let rpc = Rpc::new([
        identity(),
        batch([compute(1, -1), storage(1), extension(2)]),
    ]);
    assert!(
        get_network_resource_settings(&rpc.rpc())
            .await
            .unwrap_err()
            .is(RES_006)
    );
}

#[tokio::test]
async fn negative_read_rate() {
    let rpc = Rpc::new([
        identity(),
        batch([compute(1, 2), storage(-1), extension(2)]),
    ]);
    assert!(
        get_network_resource_settings(&rpc.rpc())
            .await
            .unwrap_err()
            .is(RES_006)
    );
}

#[tokio::test]
async fn negative_write_rate() {
    let rpc = Rpc::new([
        identity(),
        batch([compute(1, 2), storage(1), extension(-1)]),
    ]);
    assert!(
        get_network_resource_settings(&rpc.rpc())
            .await
            .unwrap_err()
            .is(RES_006)
    );
}

#[tokio::test]
async fn preserves_rpc_failure() {
    let rpc = Rpc::default();
    rpc.push(Err(GEN_000.error("offline")));
    rpc.push(Ok(batch([])));
    let err = get_network_resource_settings(&rpc.rpc()).await.unwrap_err();
    assert!(err.is(RES_006));
    assert!(
        std::error::Error::source(&err)
            .unwrap()
            .to_string()
            .contains("offline")
    );
}
