# Simulate and measure a contract call

Use a real guest when testing serialization, authorization, budgets or storage. The environment runs Soroban through the Rust host. The client still has to load the interface, prepare a transaction, sign for the correct network, submit and read a result. For a quick check of the client's encoding logic alone, use [typed values](values.md).

## Inspect a preflight without committing

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-simulation
```

The [upload example](../../examples/environment/simulation.rs) builds an unsigned `InvokeHostFunction` for the bundled counter Wasm. `env.simulate(&draft)` returns an RPC-shaped value. Its footprint includes a writable contract-code key. Comparing snapshots before and after shows that the upload has not happened.

Run the following from the repository root. The unsigned draft includes the next source sequence and a single upload. Compare the stored state before and after preflight, including the payer's balance and sequence.

```rust
use stellar_colibri_testkit::env::{StellarEnv, xdr::*};

fn preview(env: &StellarEnv, draft: &TransactionEnvelope)
    -> Result<SorobanTransactionData, Box<dyn std::error::Error>>
{
    let result = env.simulate(draft)?;
    if let Some(error) = result.get("error") {
        return Err(format!("Soroban preflight failed with {error}").into());
    }
    let encoded = result["transactionData"].as_str().ok_or("Missing transaction data")?;
    let data = SorobanTransactionData::from_xdr_base64(encoded, Limits::none())?;
    assert_eq!(result["minResourceFee"], data.resource_fee.to_string());
    Ok(data)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    use stellar_colibri::{LocalSigner, transaction::TransactionBuilder};

    let env = StellarEnv::new();
    let owner = LocalSigner::from_seed([1; 32]).public_key();
    let account = env.fund(&owner)?;
    let wasm = std::fs::read("examples/contract/contract/counter.wasm")?;
    let upload = Operation {
        source_account: None,
        body: OperationBody::InvokeHostFunction(InvokeHostFunctionOp {
            host_function: HostFunction::UploadContractWasm(wasm.try_into()?),
            auth: Default::default(),
        }),
    };
    let draft = TransactionBuilder::new(owner).sequence(account.seq_num.0)
        .timeout(60).operation(upload).build_at(env.header().scp_value.close_time.0)?;
    let before = env.snapshot().to_json();
    let data = preview(&env, &draft)?;
    assert!(data.resources.instructions > 0);
    assert!(data.resources.footprint.read_write.iter()
        .any(|key| matches!(key, LedgerKey::ContractCode(_))));
    assert_eq!(env.snapshot().to_json(), before);
    Ok(())
}
```

Simulate a transaction with a single Soroban operation and no memo. A malformed draft can fail the Rust call. A host failure can instead arrive as `error` in the returned object. Check both before using `transactionData`. The decoded footprint separates read-only and read-write keys. For a host invocation, review any authorization entries and returned value under `results`. The normal client pipeline assembles the budget and signs the prepared transaction for you.

## Deploy, preview a write and commit it

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-counter
```

The following example runs from the repository root and reads [the bundled counter](../../examples/contract/contract/counter.wasm). For a different working directory, adjust the file path. The [test dependencies](environment.md#add-a-test-dependency) plus `serde_json` are sufficient.

```rust
use serde_json::json;
use stellar_colibri::{DeployOptions, LocalSigner, TransactionConfig, TransactionFee};
use stellar_colibri_testkit::env::{EnvConfig, NetworkPreset, StellarEnv, xdr::Hash};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let wasm = std::fs::read("examples/contract/contract/counter.wasm")?;
    let env = StellarEnv::with_config(EnvConfig {
        preset: Some(NetworkPreset::Testnet),
        timestamp: 1_700_000_000,
        ..Default::default()
    })?;
    let owner = LocalSigner::from_seed([7; 32]);
    env.fund(&owner.public_key())?;
    let client = env.client();
    let tx = || TransactionConfig::signed_by(&owner)
        .fee(TransactionFee::Base(100))
        .timeout(60);
    let mut counter = client.wasm(&wasm);
    counter.load_spec_from_wasm()?;
    counter.upload_wasm(tx()).await?;
    counter.deploy(tx(), DeployOptions::default().salt([5; 32])).await?;

    let height = env.header().ledger_seq;
    assert_eq!(counter.read("increment", &json!({"by": 3})).await?, 3);
    assert_eq!(counter.read("count", &json!({})).await?, 0);
    assert_eq!(env.header().ledger_seq, height);

    let result = counter.invoke("increment", &json!({"by": 3}), tx()).await?;
    assert_eq!(counter.read("count", &json!({})).await?, 3);
    let hash: Hash = result.hash.parse()?;
    let receipt = env.receipt(&hash.0).ok_or("No increment receipt")?;
    assert!(receipt.is_success());
    let metrics = receipt.host_metrics();
    assert!(metrics["cpu_insn"] > 0);
    assert!(metrics["mem_byte"] > 0);
    assert!(receipt.result.fee_charged > receipt.inclusion_rate);
    Ok(())
}
```

`read("increment", …)` previews the write and returns 3. Reading `count` still yields zero. The value changes only after `invoke` commits. An upload installs code. Deployment creates an instance and runs the constructor. If the client cannot find the instance, verify deployment, the ID, the network and [storage lifetime](environment-archive.md).

## Interpret the counters

`simulate` returns a resource request with a safety margin. After inclusion, call `receipt.host_metrics()` to inspect actual host usage such as `cpu_insn`, `mem_byte` and `ledger_write_byte`. For instance, `mem_byte` is memory charged to the contract by the host. It excludes the memory used by your test process. `receipt.result.fee_charged` is the settled total in stroops after any refund. A classic transaction has no host counters. Failed host invocations can have partial counters. Exact replay also requires the same envelope, footprint, ledger entries, lifetimes, ledger time, protocol, authorization and relevant randomness.

A TTL-only operation also has no guest counters. Treat a missing key as unavailable. Avoid substituting zero when comparing two measurements. A real application should use `metrics.get("cpu_insn")` if the operation might not invoke a guest.

The [counter program](../../examples/environment/counter.rs) forks a deployed instance. In the more expensive branch it raises the inclusion bid and doubles the instruction price. Both invocations do comparable work and the assertions require equal CPU and memory usage. The higher-priced branch pays more. Check the original instance last to prove that neither branch mutated the shared fixture.

If resource usage differs, compare the Wasm bytes, arguments, authorization tree, ledger key contents, entry lifetimes and protocol settings. If only the settled fee changes, check prices, the rent window, event bytes and refunds before adjusting a threshold.

## Reference and examples

[Upload preflight](../../examples/environment/simulation.rs) · [Counter and fee comparison](../../examples/environment/counter.rs) · [Contract client](contracts.md)

[Fork a ledger and isolate test cases](environment-forks.md) · [Expire, extend and restore contract storage](environment-archive.md) · [Compare a replay with Stellar Core](environment-parity.md)

[`stellar_colibri_testkit::env`](../reference/testkit/env.md) · [Runnable ledger examples](../../examples/environment/README.md) · [All guides](../SUMMARY.md) · [API reference](../reference/README.md)
