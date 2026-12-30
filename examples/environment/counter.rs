//! Measure how a price change affects the same contract on isolated ledger forks.
use colibri_examples::ExampleResult;
use serde_json::json;
use stellar_colibri::{DeployOptions, LocalSigner, TransactionConfig, TransactionFee};
use stellar_colibri_testkit::env::{EnvConfig, NetworkPreset, StellarEnv, xdr::Hash};

const WASM: &[u8] = include_bytes!("../contract/contract/counter.wasm");

#[tokio::main]
async fn main() -> ExampleResult {
    let env = StellarEnv::with_config(EnvConfig {
        preset: Some(NetworkPreset::Testnet),
        timestamp: 1_700_000_000,
        ..EnvConfig::default()
    })?;
    let owner = LocalSigner::from_seed([7; 32]);
    let client = env.client();
    client.fund(&owner.public_key()).await?;
    let config = |fee| {
        TransactionConfig::signed_by(&owner)
            .fee(TransactionFee::Base(fee))
            .timeout(60)
    };

    let mut counter = client.wasm(WASM);
    counter.load_spec_from_wasm()?;
    counter.upload_wasm(config(100)).await?;
    counter
        .deploy(config(100), DeployOptions::default().salt([5; 32]))
        .await?;
    let id = counter.id()?.clone();

    // A simulated invocation returns its value without committing the write.
    assert_eq!(counter.read("increment", &json!({"by": 3})).await?, 3);
    assert_eq!(counter.read("count", &json!({})).await?, 0);

    let mut original_usage = None;
    for (by, base) in [(3, 100), (7, 400)] {
        let branch = env.fork();
        let mut fees = branch.fees();
        fees.base = base;
        if base == 400 {
            fees.instructions *= 2;
        }
        branch.set_fees(&fees)?;
        let c = branch.client();
        let mut contract = c.contract(id.clone());
        contract.load_spec_from_network().await?;
        let result = contract
            .invoke("increment", &json!({"by": by}), config(u64::from(base)))
            .await?;
        let count: u32 = contract.read_as("count", vec![]).await?;
        assert_eq!(count, by);
        let hash: Hash = result.hash.parse()?;
        let receipt = branch.receipt(&hash.0).ok_or("No confirmed increment")?;
        let usage = receipt.host_metrics();
        let cpu = usage["cpu_insn"];
        let memory = usage["mem_byte"];
        let charged = receipt.result.fee_charged;
        if let Some((previous_cpu, previous_memory, previous_fee)) = original_usage {
            assert_eq!((cpu, memory), (previous_cpu, previous_memory));
            assert!(charged > previous_fee);
        } else {
            original_usage = Some((cpu, memory, charged));
        }
        println!(
            "Count is {count}. CPU used {cpu} instructions and memory used {memory} bytes. Charged {charged} stroops."
        );
    }
    assert_eq!(counter.read("count", &json!({})).await?, 0);
    assert_eq!(env.fees().base, 100);
    Ok(())
}
