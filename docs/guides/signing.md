# Choose a signer and inspect authorization

Signing an application message, a transaction envelope and a Soroban authorization entry produces three different pieces of evidence. Select the narrowest capability your call needs.

```rust
use stellar_colibri::{LocalSigner, Result, signer::verify_message};

fn main() -> Result<()> {
    let owner = LocalSigner::generate_random();
    let signature = owner.sign_message(b"order 817")?;
    assert!(verify_message(&owner.public_key(), b"order 817", &signature));
    assert!(!verify_message(&owner.public_key(), b"order 818", &signature));
    Ok(())
}
```

## Match capabilities to the transaction

| Choice | Use it for | Check before signing |
| --- | --- | --- |
| `LocalSigner` | In-process keypair, including disposable accounts | Intended address and network |
| `ExternalRawSigner` | A provider that performs the raw signing operation | Public identity and supported capability |
| `DelegatedSigner` | A signer acting for another target | Target chain and required weight |
| `HashXSigner` | A registered hash preimage | Submission reveals the preimage |
| `PreAuthorizedTransactionSigner` | An account configured for this precise transaction | Final hash, including memo and sequence |
| `Ed25519SignedPayloadSigner` | An extra signer bound to payload bytes | Exact payload and public key |

`TransactionConfig::signed_by` provides a local signer for the envelope and Soroban authorization. With a custom `Signers` set, supply each capability explicitly. For classic operations inspect `auth::classic_threshold`, the effective operation source and signer weights. A fee bump adds an outer signature requirement.

## Inspect an authorization entry

```rust
use stellar_colibri::{auth, xdr::SorobanAuthorizationEntry};

fn needs_attention(entry: &SorobanAuthorizationEntry, ledger: u32) -> bool {
    let status = auth::check_readiness(entry, ledger);
    status.expired || !status.unsigned_by.is_empty() || !status.ready
}
```

Use `auth::inspect` to show requested invocations. Review the whole tree and the network before authorizing. Readiness is a structural check. Enforcement simulation and the network determine whether the supplied authorization succeeds. After changing arguments or expiration, collect signatures for the new request.

## Prepare alternative signer identities

```rust
use stellar_colibri::{LocalSigner, Result, signer::{Ed25519SignedPayloadSigner, HashXSigner,
                      PreAuthorizedTransactionSigner}};

fn main() -> Result<()> {
    let local = LocalSigner::generate_random();
    let _payload = Ed25519SignedPayloadSigner::from_payload(local, b"invoice-7")?;
    assert!(PreAuthorizedTransactionSigner::from_hash([1u8; 31]).is_err());
    assert!(HashXSigner::from_preimage([2u8; 65]).is_err());
    Ok(())
}
```

The transaction hash must contain exactly 32 bytes. A HashX preimage is limited to 64 bytes. Use `from_transaction` with the network passphrase for a pre-authorized envelope. Constructing a signer does not add it to an account or assign it a weight. The runnable scenarios below cover registration and use.

## Reference and examples

[`stellar_colibri::signer`](../reference/runtime/signer.md) · [`stellar_colibri::auth`](../reference/runtime/auth.md)

[Sign a message](../../examples/message-signing/README.md) · [Authorize through delegated accounts](../../examples/delegated-signers/README.md) · [Add a Hash-X precondition](../../examples/hash-x-signer/README.md) · [Pre-authorize one exact transaction](../../examples/pre-authorized-transaction-signer/README.md) · [Require a signature over another transaction](../../examples/signed-payload-signer/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
