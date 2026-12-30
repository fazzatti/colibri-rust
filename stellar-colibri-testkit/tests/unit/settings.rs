use super::*;

#[test]
fn defaults_bounds_and_atomic_clock() {
    let cfg = StellarEnv::default().config();
    for invalid in [
        EnvConfig {
            timestamp: 0,
            sequence: 0,
            ..cfg.clone()
        },
        EnvConfig {
            passphrase: " ".into(),
            ..cfg.clone()
        },
        EnvConfig {
            close_seconds: 0,
            ..cfg.clone()
        },
        EnvConfig {
            capacity: 0,
            ..cfg.clone()
        },
        EnvConfig {
            history: 0,
            ..cfg.clone()
        },
        EnvConfig {
            funding: 999,
            ..cfg.clone()
        },
    ] {
        assert!(StellarEnv::with_config(invalid).is_err())
    }
    let e = StellarEnv::with_config(EnvConfig {
        timestamp: u64::MAX - 5,
        sequence: i32::MAX as u32 - 1,
        ..cfg
    })
    .unwrap();
    assert!(e.advance_ledgers(2).is_err());
    assert!(e.advance_time(6).is_err());
    e.advance_time(1).unwrap();
    assert!(e.close_ledger().is_err());
    assert_eq!(e.advance_ledgers(0).unwrap(), i32::MAX as u32 - 1);
    let e = env();
    assert!(e.create_account(&id(1), i64::MAX).is_err());
    assert!(e.create_account(&id(5), 1).is_err());
    let a = e.create_account(&id(5), 10_000_000).unwrap();
    assert_eq!(e.fund(&id(5)).unwrap(), a);
    assert_eq!(e.balance(&id(6)), None);
}

#[test]
fn rate_changes_are_atomic_and_survive_restores() {
    let e = env();
    let original = e.fees();
    let rates = FeeSchedule {
        base: 456,
        instructions: 77,
        write_kib: 123,
        history_kib: 345,
        read_entry: 67,
        read_kib: 11,
        write_entry: 34,
        events_kib: 56,
        bandwidth_kib: 78,
    };
    let old = e.snapshot();
    e.set_fees(&rates).unwrap();
    assert_eq!(e.fees(), rates);
    let r = ok(&e, 1, xlm(2, 100));
    assert_eq!(r.result.fee_charged, 456);
    assert_eq!(e.header().fee_pool, 456);
    let clone = Snapshot::from_json(&e.snapshot().to_json())
        .unwrap()
        .restore();
    assert_eq!(clone.fees(), rates);
    assert!(
        e.set_fees(&FeeSchedule {
            base: 0,
            read_entry: -1,
            ..rates.clone()
        })
        .is_err()
    );
    assert_eq!(e.fees(), rates);
    assert_eq!(old.restore().fees(), original);
    e.set_base_fee(0);
    assert_eq!(ok(&e, 1, xlm(2, 1)).result.fee_charged, 0);
}

#[test]
fn refuse_incoherent_host_settings() {
    use ConfigSettingEntry as C;
    use ConfigSettingId as I;
    let e = env();
    let C::StateArchival(a) = setting(&e, I::StateArchival) else {
        panic!()
    };
    let C::ContractComputeV0(c) = setting(&e, I::ContractComputeV0) else {
        panic!()
    };
    let C::ContractLedgerCostV0(l) = setting(&e, I::ContractLedgerCostV0) else {
        panic!()
    };
    let snap = e.snapshot().to_json();
    for v in [
        C::LiveSorobanStateSizeWindow(Default::default()),
        C::StateArchival(StateArchivalSettings {
            min_temporary_ttl: 0,
            ..a.clone()
        }),
        C::StateArchival(StateArchivalSettings {
            min_persistent_ttl: 0,
            ..a.clone()
        }),
        C::StateArchival(StateArchivalSettings {
            max_entry_ttl: 1,
            ..a.clone()
        }),
        C::StateArchival(StateArchivalSettings {
            max_entry_ttl: u32::MAX,
            ..a.clone()
        }),
        C::StateArchival(StateArchivalSettings {
            persistent_rent_rate_denominator: 0,
            ..a.clone()
        }),
        C::StateArchival(StateArchivalSettings {
            temp_rent_rate_denominator: -1,
            ..a.clone()
        }),
        C::ContractComputeV0(ConfigSettingContractComputeV0 {
            tx_memory_limit: 0,
            ..c.clone()
        }),
        C::ContractComputeV0(ConfigSettingContractComputeV0 {
            tx_max_instructions: 0,
            ..c
        }),
        C::ContractLedgerCostV0(ConfigSettingContractLedgerCostV0 {
            soroban_state_target_size_bytes: 0,
            ..l.clone()
        }),
        C::ContractLedgerCostV0(ConfigSettingContractLedgerCostV0 {
            rent_fee1_kb_soroban_state_size_high: -1,
            ..l.clone()
        }),
        C::ContractLedgerCostV0(ConfigSettingContractLedgerCostV0 {
            rent_fee1_kb_soroban_state_size_low: 500_000,
            ..l
        }),
    ] {
        assert!(e.configure(v.clone()).is_err(), "{v:?}")
    }
    assert_eq!(e.snapshot().to_json(), snap);
    e.configure(C::StateArchival(StateArchivalSettings {
        min_persistent_ttl: 10,
        ..a
    }))
    .unwrap();
    assert_eq!(e.state().book.settings().min_persistent_entry_ttl, 10);
    let mut b = e.state().book.clone();
    b.remove(
        &LedgerKeyConfigSetting {
            config_setting_id: I::ContractLedgerCostV0,
        }
        .into(),
    );
    assert!(b.validate_config().is_err());
}

#[test]
fn fixtures_expire_by_sequence_and_roundtrip_without_losing_archive() {
    let e = env();
    let native = e.entry(&ledger::account_key(&id(1))).unwrap();
    assert!(e.put_entry(native.clone(), Some(4)).is_err());
    assert!(
        e.put_entry(
            LedgerEntry {
                last_modified_ledger_seq: 5,
                ..native.clone()
            },
            None
        )
        .is_err()
    );
    e.put_entry(native, None).unwrap();
    let temp = contract_data(ContractDataDurability::Temporary);
    let durable = contract_data(ContractDataDurability::Persistent);
    assert!(e.put_entry(temp.clone(), None).is_err());
    assert!(e.put_entry(temp.clone(), Some(0)).is_err());
    for entry in [temp.clone(), durable.clone()] {
        let k = entry.to_key();
        e.put_entry(entry.clone(), Some(2)).unwrap();
        assert_eq!(e.entry(&k).unwrap(), entry);
        let ttl = e.entry(&ledger::ttl_key(&k)).unwrap();
        assert!(e.put_entry(ttl, None).is_err());
    }
    let genesis = e.state().chain[0].header.hash.clone();
    assert_eq!(e.advance_time(60).unwrap(), 1_700_000_060);
    e.set_base_fee(800);
    e.close_ledger().unwrap();
    assert_eq!(e.header().previous_ledger_hash, genesis);
    assert_eq!(e.header().scp_value.close_time, TimePoint(1_700_000_065));
    assert!(e.entry(&temp.to_key()).is_some());
    e.advance_ledgers(1).unwrap();
    for k in [temp.to_key(), durable.to_key()] {
        assert!(e.entry(&k).is_none());
        assert!(e.entry(&ledger::ttl_key(&k)).is_none());
    }
    assert!(!e.state().book.entries.contains_key(&temp.to_key()));
    assert!(e.state().book.archived(&durable.to_key()));
    let snap = e.snapshot();
    let path = tempfile::tempdir().unwrap();
    let file = path.path().join("state.json");
    snap.save(&file).unwrap();
    assert!(snap.save(&file).is_err());
    let restored = Snapshot::load(&file).unwrap();
    assert_eq!(restored.to_json(), snap.to_json());
    let mut v: Value = serde_json::from_str(&snap.to_json()).unwrap();
    v["state"]["config"]["timestamp"] = json!(1);
    assert!(Snapshot::from_json(&v.to_string()).is_err());
    v["version"] = json!(0);
    assert!(Snapshot::from_json(&v.to_string()).is_err());
    assert!(Snapshot::from_json("{}").is_err());
}

#[test]
fn replay_accepts_only_the_complete_matching_live_ttl_pair() {
    let e = with(EnvConfig {
        sequence: 40,
        ..Default::default()
    });
    let mut data = contract_data(ContractDataDurability::Persistent);
    data.last_modified_ledger_seq = 17;
    let key = data.to_key();
    let ttl_key = ledger::ttl_key(&key);
    let row = |k: &LedgerKey, modified, live_until_ledger_seq| LedgerEntry {
        last_modified_ledger_seq: modified,
        data: LedgerEntryData::Ttl(TtlEntry {
            key_hash: hash(k),
            live_until_ledger_seq,
        }),
        ..Default::default()
    };
    let ttl = row(&key, 32, 60);
    e.put_entry_with_ttl(data.clone(), ttl.clone()).unwrap();
    assert_eq!(e.entry(&key), Some(data.clone()));
    assert_eq!(e.entry(&ttl_key), Some(ttl.clone()));
    let snapshot = e.snapshot().to_json();
    let other = ledger::account_key(&id(1));
    for invalid in [
        data.clone(),
        row(&other, 12, 52),
        row(&key, 41, 61),
        row(&key, 32, 39),
    ] {
        assert!(e.put_entry_with_ttl(data.clone(), invalid).is_err());
    }
    assert!(
        e.put_entry_with_ttl(e.entry(&other).unwrap(), row(&other, 17, 60))
            .is_err()
    );
    let mut future = data.clone();
    future.last_modified_ledger_seq = 41;
    assert!(e.put_entry_with_ttl(future, row(&key, 11, 76)).is_err());
    assert_eq!(e.snapshot().to_json(), snapshot);
    let web = WebEnv::new(r#"{"sequence":40}"#).unwrap();
    assert!(web.put_entry_with_ttl("!", &b64(&ttl)).is_err());
    assert!(web.put_entry_with_ttl(&b64(&data), "!").is_err());
    assert!(web.put_entry_with_ttl(&b64(&data), &b64(&data)).is_err());
    web.put_entry_with_ttl(&b64(&data), &b64(&ttl)).unwrap();
    assert_eq!(web.entry(&b64(&ttl_key)).unwrap(), Some(b64(&ttl)));
    assert_eq!(web.entry(&b64(&key)).unwrap(), Some(b64(&data)));
}
