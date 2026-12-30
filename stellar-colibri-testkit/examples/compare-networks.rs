//! Optional protocol 30 checks against live networks. No signer or submission path.
#[path = "compare-networks/confirmed.rs"]
mod confirmed;
use serde_json::{Value, json};
#[path = "compare-networks/host.rs"]
mod host;
use stellar_colibri::{Client, NetworkConfig, helpers::asset_contract_id};
use stellar_colibri_testkit::env::{EnvConfig, NetworkPreset, StellarEnv, xdr::*};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn decode<T: ReadXdr>(value: &Value) -> Result<T> {
    Ok(T::from_xdr_base64(
        value.as_str().ok_or("missing XDR")?,
        Limits {
            len: 16 << 20,
            depth: 512,
        },
    )?)
}

async fn entries(client: &Client, keys: &[LedgerKey]) -> Result<Value> {
    let keys = keys
        .iter()
        .map(|key| key.to_xdr_base64(Limits::none()))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(client
        .rpc()
        .request("getLedgerEntries", json!({"keys":keys}))
        .await?)
}

struct Settings {
    data: Value,
    sampled_at: u32,
    period: u32,
}

impl Settings {
    async fn fetch(client: &Client, preset: NetworkPreset) -> Result<Self> {
        let data = client
            .rpc()
            .request("getLedgerEntries", StellarEnv::settings_request())
            .await?;
        let pinned = StellarEnv::for_network(preset);
        let mut sampled_at = None;
        let mut refreshed = vec![];
        for row in data["entries"]
            .as_array()
            .ok_or("missing network settings")?
        {
            let LedgerEntryData::ConfigSetting(value) = decode(&row["xdr"])? else {
                return Err("unexpected configuration entry".into());
            };
            let id = value.discriminant();
            if id == ConfigSettingId::LiveSorobanStateSizeWindow {
                sampled_at = Some(serde_json::from_value(
                    row["lastModifiedLedgerSeq"].clone(),
                )?);
            }
            // Never silently update governance settings to make a comparison pass.
            if pinned.setting(id).as_ref() != Some(&value) {
                assert!(
                    matches!(
                        id,
                        ConfigSettingId::LiveSorobanStateSizeWindow
                            | ConfigSettingId::EvictionIterator
                    ),
                    "{preset:?} governance setting {id:?} changed"
                );
                refreshed.push(id);
            }
        }
        pinned.load_settings(&data)?;
        let Some(ConfigSettingEntry::StateArchival(archive)) =
            pinned.setting(ConfigSettingId::StateArchival)
        else {
            return Err("missing state archival settings".into());
        };
        println!(
            "{preset:?} verified {} stored settings at ledger {}. Refreshed {refreshed:?}",
            data["entries"].as_array().unwrap().len(),
            data["latestLedger"]
        );
        Ok(Self {
            data,
            sampled_at: sampled_at.ok_or("no state-size sample")?,
            period: archive.live_soroban_state_size_window_sample_period,
        })
    }

    fn contains(&self, sequence: u32) -> bool {
        sequence >= self.sampled_at && sequence - self.sampled_at < self.period
    }
}

fn load_network(
    client: &Client,
    preset: NetworkPreset,
    header: &LedgerHeader,
    settings: &Settings,
) -> Result<StellarEnv> {
    let env = StellarEnv::with_config(EnvConfig {
        preset: Some(preset),
        passphrase: client.network().passphrase().into(),
        sequence: header.ledger_seq,
        timestamp: header.scp_value.close_time.0,
        ..Default::default()
    })?;
    let local = env.header();
    assert_eq!(local.ledger_version, header.ledger_version);
    assert_eq!(local.base_fee, header.base_fee);
    assert_eq!(local.base_reserve, header.base_reserve);
    assert_eq!(local.max_tx_set_size, header.max_tx_set_size);
    env.load_settings(&settings.data)?;
    Ok(env)
}

fn envelope(host_function: HostFunction) -> TransactionEnvelope {
    let op = OperationBody::InvokeHostFunction(InvokeHostFunctionOp {
        host_function,
        auth: Default::default(),
    });
    TransactionEnvelope::Tx(TransactionV1Envelope {
        tx: Transaction {
            source_account: MuxedAccount::Ed25519(Uint256([41; 32])),
            fee: 100,
            seq_num: SequenceNumber(1),
            operations: vec![Operation {
                body: op,
                source_account: None,
            }]
            .try_into()
            .unwrap(),
            ..Default::default()
        },
        ..Default::default()
    })
}

async fn compare(
    client: &Client,
    env: &StellarEnv,
    settings: &mut Settings,
    name: &str,
    tx: TransactionEnvelope,
) -> Result<()> {
    let params = json!({"transaction":tx.to_xdr_base64(Limits::none())?,"useUpgradedAuth":true});
    let mut live = client
        .rpc()
        .request("simulateTransaction", params.clone())
        .await?;
    let mut sim_sequence: u32 = serde_json::from_value(live["latestLedger"].clone())?;
    // Sync again if the network sampled a new state size during this run.
    if !settings.contains(sim_sequence) {
        *settings = Settings::fetch(client, env.config().preset.unwrap()).await?;
        env.load_settings(&settings.data)?;
        live = client.rpc().request("simulateTransaction", params).await?;
        sim_sequence = serde_json::from_value(live["latestLedger"].clone())?;
        assert!(
            settings.contains(sim_sequence),
            "inconsistent RPC rent window"
        );
    }
    let gap = sim_sequence
        .checked_sub(env.header().ledger_seq)
        .ok_or("stale simulation")?;
    if gap > 64 {
        return Err("network moved too far during comparison".into());
    }
    env.advance_ledgers(gap)?;
    let local = env.simulate(&tx)?;
    for (side, v) in [("live", &live), ("local", &local)] {
        if let Some(error) = v.get("error") {
            return Err(format!(
                "{name} {side} simulation failed on {}. {error}",
                v["latestLedger"]
            )
            .into());
        }
    }
    let actual: SorobanTransactionData = decode(&local["transactionData"])?;
    let expected: SorobanTransactionData = decode(&live["transactionData"])?;
    assert_eq!(actual, expected, "{name} resources or fees");
    assert_eq!(live["minResourceFee"], local["minResourceFee"]);
    if name != "extend native instance TTL" {
        let expected = live["results"][0]["xdr"]
            .as_str()
            .ok_or("missing return XDR")?;
        assert_eq!(expected, local["results"][0]["xdr"]);
        let auth = |v: &Value| {
            v["results"][0]["auth"]
                .as_array()
                .cloned()
                .unwrap_or_default()
        };
        assert_eq!(auth(&live), auth(&local), "{name} authorization");
    }
    if name == "upload" {
        let expected = live["stateChanges"]
            .as_array()
            .ok_or("missing upload change")?;
        let actual = local["stateChanges"].as_array().unwrap();
        assert_eq!(expected.len(), 1);
        assert_eq!(actual.len(), 1);
        for field in ["type", "key", "before", "after"] {
            assert_eq!(expected[0][field], actual[0][field], "upload {field}");
        }
    }
    if live.get("cost").is_some() {
        assert_eq!(live["cost"], local["cost"]);
    }
    let r = actual.resources;
    println!(
        "  {name} at {} matched. {} instructions, {} disk bytes read, {} bytes written, {} stroops",
        live["latestLedger"], r.instructions, r.disk_read_bytes, r.write_bytes, actual.resource_fee
    );
    Ok(())
}

async fn checks(preset: NetworkPreset, network: NetworkConfig) -> Result<()> {
    let client = Client::new(network)?;
    let info = client.rpc().request("getNetwork", json!({})).await?;
    assert_eq!(info["passphrase"], client.network().passphrase());
    let latest = client.rpc().request("getLatestLedger", json!({})).await?;
    let header: LedgerHeader = decode(&latest["headerXdr"])?;
    assert_eq!(info["protocolVersion"], 30);
    let mut settings = Settings::fetch(&client, preset).await?;
    let env = load_network(&client, preset, &header, &settings)?;

    // A small custom section makes this an upload of new code on both networks.
    let mut code = include_bytes!("../../examples/contract/contract/counter.wasm").to_vec();
    code.extend_from_slice(b"\x00\x0c\x07colibri");
    code.extend_from_slice(&header.ledger_seq.to_be_bytes());
    compare(
        &client,
        &env,
        &mut settings,
        "upload",
        envelope(HostFunction::UploadContractWasm(code.try_into()?)),
    )
    .await?;

    let id = asset_contract_id(client.network().passphrase(), &Asset::Native)?;
    let address = ScAddress::Contract(id);
    let instance = LedgerKey::ContractData(LedgerKeyContractData {
        contract: address.clone(),
        key: ScVal::LedgerKeyContractInstance,
        durability: ContractDataDurability::Persistent,
    });
    let data = entries(&client, std::slice::from_ref(&instance)).await?;
    let row = &data["entries"][0];
    env.put_entry(
        LedgerEntry {
            data: decode(&row["xdr"])?,
            ext: decode(&row["extXdr"])?,
            last_modified_ledger_seq: serde_json::from_value(row["lastModifiedLedgerSeq"].clone())?,
        },
        Some(serde_json::from_value(row["liveUntilLedgerSeq"].clone())?),
    )?;
    for method in ["symbol", "decimals"] {
        let call = HostFunction::InvokeContract(InvokeContractArgs {
            contract_address: address.clone(),
            function_name: ScSymbol(method.try_into()?),
            args: Default::default(),
        });
        compare(&client, &env, &mut settings, method, envelope(call)).await?;
    }
    let tx = TransactionEnvelope::Tx(TransactionV1Envelope {
        tx: Transaction {
            source_account: MuxedAccount::Ed25519(Uint256([41; 32])),
            fee: 100,
            seq_num: SequenceNumber(1),
            ext: TransactionExt::V1(SorobanTransactionData {
                resources: SorobanResources {
                    footprint: LedgerFootprint {
                        read_only: vec![instance].try_into()?,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                ..Default::default()
            }),
            operations: vec![Operation {
                body: OperationBody::ExtendFootprintTtl(ExtendFootprintTtlOp {
                    extend_to: 3_110_399,
                    ..Default::default()
                }),
                source_account: None,
            }]
            .try_into()?,
            ..Default::default()
        },
        ..Default::default()
    });
    compare(
        &client,
        &env,
        &mut settings,
        "extend native instance TTL",
        tx,
    )
    .await?;
    confirmed::check(&client, preset, &latest, &settings).await
}

#[tokio::main]
async fn main() -> Result<()> {
    checks(NetworkPreset::Testnet, NetworkConfig::testnet()).await?;
    checks(NetworkPreset::Mainnet, NetworkConfig::mainnet()).await
}
