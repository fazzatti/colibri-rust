# ObjectClient

Typed Stellar contract client for Rust.

```rust
use constructor_only::ObjectClient;
use stellar_colibri::{Client, ContractId, Result};

fn connect(client: Client, id: ContractId) -> Result<ObjectClient> {
    ObjectClient::from_id(client, id)
}
```

Use `read().await` to simulate and `invoke(config).await` to submit a method.
`call()` exposes the native contract call and `operation()` makes an operation
for a custom pipeline. Contract error matching is opt-in with `with_errors`.
Types, named inputs, declared events and embedded ABI metadata are available in
`types`, `methods`, `events` and `constants`.

Keep handwritten code in `src/lib.rs` or separate modules. Regenerate only
`src/generated`. A custom scaffold is preserved on subsequent runs.
