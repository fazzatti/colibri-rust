# All guides

[SDK guide](README.md) · [API reference](reference/README.md) · [Examples](../examples/README.md)

## Build your first client

- [Install the SDK and run a local program](guides/start.md)
- [Connect a client and fund a test account](guides/networks.md)
- [Use RPC directly or inject a transport](guides/transport.md)
- [Diagnose failures and decide when to retry](guides/errors.md)

## Represent Stellar data

- [Accounts, addresses and muxed recipients](guides/accounts.md)
- [Amounts, precision and rounding](guides/amounts.md)
- [XDR, validation and diagnostic data](guides/encoding.md)
- [Typed values, dynamic maps and specifications](guides/values.md)
- [Control metadata caching](guides/cache.md)

## Move assets

- [Build a payment and follow its receipt](guides/payments.md)
- [Classic assets, trustlines and token contracts](guides/assets.md)
- [Choose a signer and inspect authorization](guides/signing.md)
- [Fee policies and Soroban resources](guides/fees.md)
- [Claimable balances and sponsored reserves](guides/claims.md)
- [Offers, exact prices and liquidity pools](guides/markets.md)

## Call contracts

- [Read, simulate and invoke a contract](guides/contracts.md)
- [Deploy code and inspect an interface](guides/deploy.md)
- [Filter events and decode their payloads](guides/events.md)

## Customize execution

- [Change a pipeline with Convee](guides/pipelines.md)
- [Run individual transaction processes](guides/processes.md)
- [Sponsor fees, require memos and lease channels](guides/plugins.md)

## Read the ledger

- [Read current state and expiration ledgers](guides/ledger.md)
- [Parse closed ledgers and operation IDs](guides/history.md)
- [Stream, checkpoint and resume](guides/streams.md)

## Discover and authenticate

- [Discover an anchor and its endpoints](guides/discovery.md)
- [Authenticate with SEP-10 or SEP-45](guides/webauth.md)
- [Create and style an identicon](guides/identicons.md)

## Test an application

- [Test applications on an in-memory ledger](guides/environment.md)
- [Start, share and remove Stellar Quickstart](guides/quickstart.md)
- [Record tests and inspect execution evidence](guides/recorder.md)

## Generate typed clients

- [Generate a module or a Cargo package](guides/bindings.md)
- [Call generated methods and handle ABI changes](guides/generated.md)

## Verify a build

- [Choose a target and a verification recipe](guides/verification.md)
- [Limit source, image and Docker access](guides/isolation.md)
- [Select an artifact and interpret the report](guides/evidence.md)
- [Customize the verification pipeline](guides/stages.md)

## API reference

- [stellar_colibri](reference/runtime/README.md)
- [stellar_colibri_testkit](reference/testkit/README.md)
- [stellar_colibri_bindgen](reference/bindings/README.md)
- [stellar_colibri_verify](reference/verifier/README.md)
