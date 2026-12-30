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

Here the client is holding a request with an unsigned address credential. The test checks its status immediately before and at the SDK's expiration threshold without using a signer to approve the request.

```rust
use stellar_colibri::{auth, xdr::SorobanAuthorizationEntry};

fn needs_attention(entry: &SorobanAuthorizationEntry, ledger: u32) -> bool {
    let status = auth::check_readiness(entry, ledger);
    status.expired || !status.unsigned_by.is_empty() || !status.ready
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    use stellar_colibri::{LocalSigner, xdr::*};

    let owner = LocalSigner::from_seed([3; 32]);
    let contract = ScAddress::Contract(ContractId(Hash([0; 32])));
    let entry = SorobanAuthorizationEntry {
        credentials: SorobanCredentials::Address(SorobanAddressCredentials {
            address: owner.address(),
            nonce: 7,
            signature_expiration_ledger: 42,
            signature: ScVal::Void,
        }),
        root_invocation: auth::InvocationParams::new(contract, "increment", vec![ScVal::U32(1)])?
            .try_into()?,
    };
    assert!(needs_attention(&entry, 41));
    let current = auth::check_readiness(&entry, 41);
    assert_eq!(current.unsigned_by, [owner.address()]);
    assert!(!current.expired);
    assert!(auth::check_readiness(&entry, 42).expired);
    Ok(())
}
```

The SDK treats the entry as expired for readiness when the current ledger reaches `signature_expiration_ledger`. At 41 the missing signature alone blocks readiness. At 42 the caller must also refresh the expiration and collect authorization again.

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

## Verify what a transaction signature covers

Use an unsigned transaction with an explicit sequence and time bound for an offline test. After signing, recompute the digest from the same network passphrase. The test also checks that the same signature fails verification in a different domain.

```rust
use stellar_colibri::{
    Client, LocalSigner, NetworkConfig, Result,
    signer::{signatures, transaction_hash, verify_decorated},
    transaction::TransactionBuilder
};

fn main() -> Result<()> {
    let owner = LocalSigner::from_seed([1; 32]);
    let destination = LocalSigner::from_seed([2; 32]).public_key();
    let mut network = NetworkConfig::custom("Local signing test");
    network.set_rpc_url("https://rpc.example.org")?;
    let client = Client::new(network.clone())?;
    let op = client.native_xlm().transfer_operation(destination, "1", None)?;
    let draft = TransactionBuilder::new(owner.public_key()).sequence(40)
        .timeout(90).operation(op).build_at(1_700_000_000)?;
    let signed = owner.sign_envelope(&draft, network.passphrase())?;
    let digest = transaction_hash(&draft, network.passphrase())?;
    assert_eq!(transaction_hash(&signed, network.passphrase())?, digest);
    let signature = &signatures(&signed)[0];
    assert!(verify_decorated(&owner.signer_key(), &digest, signature));
    let other = transaction_hash(&signed, "Other local signing test")?;
    assert!(!verify_decorated(&owner.signer_key(), &other, signature));
    Ok(())
}
```

The helper constructs a native operation locally. The fixed seeds and expired fixture bounds are for an offline check only. Confirm the actual network, source, destination, amounts, fees and preconditions before asking a signer to sign. Changing those transaction contents requires a fresh signature. Appending a valid envelope signature leaves the ordinary transaction hash unchanged.

## Review a multi-party request

A signer proving control of a key does not establish that all account thresholds have been met. Inspect each operation source and the account's current signer weights. For a fee bump, keep the signed inner transaction intact, identify the outer fee payer and track the outer hash. For Soroban, review each requested invocation and nested call before approving the authorization entry.

An expired authorization or changed invocation can invalidate an otherwise well-formed signature. Re-simulate with the current state and collect fresh approval for the changed request. Never log the secret, a HashX preimage or unredacted signing prompts. See [delegated signer examples](../../examples/delegated-signers/README.md) for nested authorization.

## Reference and examples

[`stellar_colibri::signer`](../reference/runtime/signer.md) · [`stellar_colibri::auth`](../reference/runtime/auth.md)

[Sign a message](../../examples/message-signing/README.md) · [Authorize through delegated accounts](../../examples/delegated-signers/README.md) · [Add a Hash-X precondition](../../examples/hash-x-signer/README.md) · [Pre-authorize one exact transaction](../../examples/pre-authorized-transaction-signer/README.md) · [Require a signature over another transaction](../../examples/signed-payload-signer/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
