# Deploy code and inspect an interface

A Wasm hash identifies code. A contract ID identifies an instance with its own state. Several deployments can use the same code. Start by inspecting the bytes you intend to upload.

## Check a token interface offline

Run this from the repository root with the [bundled counter](../../examples/contract/contract/counter.wasm). The spec is valid. The counter offers a different interface from a token, so the call should return `Ok(false)`. Invalid Wasm takes the error path.

```rust
use stellar_colibri::{Client, Result, standards};

fn looks_like_token(client: &Client, wasm: &[u8]) -> Result<bool> {
    let mut contract = client.wasm(wasm);
    contract.load_spec_from_wasm()?;
    contract.matches_interface(standards::SEP41.latest())
}

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let client = Client::new(stellar_colibri::NetworkConfig::testnet())?;
    let bytes = std::fs::read("examples/contract/contract/counter.wasm")?;
    assert!(!looks_like_token(&client, &bytes)?);
    assert!(looks_like_token(&client, b"invalid wasm").is_err());
    Ok(())
}
```

`matches_interface` gives a yes or no answer. Use `analyze_interface` to identify missing functions or mismatched parameters and user types. `inspect_standards` checks a set of providers. Pick `version` for reproducible compatibility checks and handle an unknown version explicitly. A matching ABI alone cannot establish implementation behavior.

## Upload, then instantiate

This function submits two transactions. The example assumes a contract with no constructor arguments. Give it a funded test signer. Use a fresh configuration for each submission so the client can read the updated sequence.

```no_run
use stellar_colibri::{Client, ContractId, LocalSigner, Result, TransactionConfig,
                      contract::DeployOptions};

async fn install(client: &Client, wasm: &[u8], owner: &LocalSigner) -> Result<ContractId> {
    let mut contract = client.wasm(wasm);
    let config = || TransactionConfig::signed_by(owner).timeout(90);
    let upload = contract.upload_wasm(config()).await?;
    println!("Upload confirmed {}", upload.hash);
    let create = contract.deploy(config(), DeployOptions::default()).await?;
    println!("Deployment confirmed {}", create.hash);
    Ok(contract.id()?.clone())
}
```

`DeployOptions` defaults to a fresh salt and `ConstructorArgs::None`. Use `salt([u8; 32])` with a chosen 32-byte value for reproducible address derivation. `raw_constructor` accepts ordered values. `constructor` accepts named JSON and needs the loaded spec for `__constructor`. Use `deploy_operation` when composing your own pipeline.

If creation fails after a confirmed upload, check the stored code hash before deciding to upload again. Retain both receipts alongside the deployment ID. To compare deployed bytes with a source build, see [build verification](verification.md).

## Compare the ABI before a release

A reported standard and a compatible interface answer different questions. To inspect a local file without trusting metadata, load the embedded specification and compare the actual methods. The counter deliberately lacks the SEP-41 token API.

```rust
use stellar_colibri::{Client, NetworkConfig, standards};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new(NetworkConfig::testnet())?;
    let bytes = std::fs::read("examples/contract/contract/counter.wasm")?;
    let mut guest = client.wasm(bytes);
    guest.load_spec_from_wasm()?;
    let report = guest.analyze_interface(standards::SEP41.latest())?;
    assert!(!report.matches);
    assert!(!report.missing_functions.is_empty());
    assert!(guest.spec()?.function("increment").is_ok());
    assert!(guest.id().is_err());
    Ok(())
}
```

The client in this example makes no network request. A handle backed by bytes can expose the spec before an instance exists. If an expected interface fails, distinguish an absent method from a method with a different signature or a missing custom type. Extra declarations alone do not invalidate the required interface. Passing the check cannot prove economic behavior or authorization policy.

## Reopen the deployed instance with a new client

Enable [the in-memory testkit](environment.md#add-a-test-dependency) and run from the repository root. A fresh handle should be able to fetch the specification using only the deployed ID and the correct network. This catches tests that accidentally rely on the installer's in-memory copy of the ABI.

```rust
use stellar_colibri::{DeployOptions, LocalSigner, TransactionConfig};
use stellar_colibri_testkit::env::StellarEnv;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    let owner = LocalSigner::from_seed([1; 32]);
    env.fund(&owner.public_key())?;
    let tx = || TransactionConfig::signed_by(&owner).timeout(60);
    let wasm = std::fs::read("examples/contract/contract/counter.wasm")?;
    let mut installer = env.client().wasm(wasm);
    installer.load_spec_from_wasm()?;
    installer.upload_wasm(tx()).await?;
    installer.deploy(tx(), DeployOptions::default().salt([7; 32])).await?;
    let id = installer.id()?.clone();
    let mut reopened = env.client().contract(id);
    reopened.load_spec_from_network().await?;
    assert_eq!(reopened.spec()?.to_xdr()?, installer.spec()?.to_xdr()?);
    let count: u32 = reopened.read_as("count", vec![]).await?;
    assert_eq!(count, 0);
    Ok(())
}
```

A fixed salt makes this installation reproducible on a fresh fixture. Reusing the same deployer and salt on an existing network can target an occupied ID. Check the deployment record before choosing a new salt or assuming the previous submission failed. For live code, verify both [the deployed build](verification.md) and the contract's initialization state.

## Reference and examples

[`stellar_colibri::interface`](../reference/runtime/interface.md) · [`stellar_colibri::interface::standards`](../reference/runtime/interface-standards.md)

[Separate metadata from interface checks](../../examples/contract-metadata/README.md) · [Inspect a deployed token interface](../../examples/sep41-compliance/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
