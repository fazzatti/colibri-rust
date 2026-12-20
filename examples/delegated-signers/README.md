# Authorize through delegated accounts

A Soroban account contract can delegate authorization to other accounts. The transaction payer signs the envelope while the delegate tree supplies the permissions required for the contract’s debit. Each example funds the account with two XLM, withdraws one and checks the exact balance delta.

Use a test network on protocol 27 or later. The [local Quickstart setup](../stellar-quickstart/README.md) includes a tested image. Each lesson uses [deployment helpers](deploy.rs) and the Wasm supplied with this repository.

## Delegate to one key

Open [direct-delegate.rs](direct-delegate.rs). From the `examples` directory, run

```sh
cargo run --locked --bin direct-delegate
```

The account trusts one Ed25519 address. Follow the delegate’s proof through the second simulation and inspect the one-XLM balance decrease.

## Authorize through a contract

Open [recursive-delegate.rs](recursive-delegate.rs). From the `examples` directory, run

```sh
cargo run --locked --bin recursive-delegate
```

The root trusts a separate contract. That contract accepts the leaf key. Both levels are represented in the authorization.

## Nest two intermediate contracts

Open [nested-delegates.rs](nested-delegates.rs). From the `examples` directory, run

```sh
cargo run --locked --bin nested-delegates
```

Two distinct instances use the same executable. The proof follows both addresses in order before reaching the signing key.

## Require independent branches

Open [branching-delegates.rs](branching-delegates.rs). From the `examples` directory, run

```sh
cargo run --locked --bin branching-delegates
```

The root requires two delegates, each with a different leaf key. The joint invocation confirms once both branches are authorized.

## Optional rebuild

Read the [asset account](contracts/delegated-asset-account/src/lib.rs) and [recursive delegate](contracts/recursive-delegate-account/src/lib.rs). Install the `wasm32v1-none` target and run `python3 contracts.py --check --setup --lesson delegated-signers` from `examples`. The interfaces are loaded directly from the checked Wasm.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
