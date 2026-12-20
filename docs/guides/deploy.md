# Deploy code and inspect an interface

A Wasm hash identifies code. A contract ID identifies an instance with its own state. Several deployments can use the same code. Start by inspecting the bytes you intend to upload.

## Check a token interface offline

```rust
use stellar_colibri::{Client, Result, standards};

fn looks_like_token(client: &Client, wasm: &[u8]) -> Result<bool> {
    let mut contract = client.wasm(wasm);
    contract.load_spec_from_wasm()?;
    contract.matches_interface(standards::SEP41.latest())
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

## Reference and examples

[`stellar_colibri::interface`](../reference/runtime/interface.md) · [`stellar_colibri::interface::standards`](../reference/runtime/interface-standards.md)

[Separate metadata from interface checks](../../examples/contract-metadata/README.md) · [Inspect a deployed token interface](../../examples/sep41-compliance/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
