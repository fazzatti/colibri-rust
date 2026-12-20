# stellar_colibri_verify::providers::target

[API reference](../README.md) · [Choose a target and a verification recipe](../../guides/verification.md)

Resolve local and ledger-backed verification targets.

## On this page

**Struct** [`DefaultVerificationTargetResolver`](#struct-defaultverificationtargetresolver) · [`NormalizedVerificationNetwork`](#struct-normalizedverificationnetwork) · [`StellarVerificationTargetResolver`](#struct-stellarverificationtargetresolver)

**Enum** [`ResolvedVerificationTarget`](#enum-resolvedverificationtarget) · [`VerificationNetwork`](#enum-verificationnetwork)

**Trait** [`VerificationTargetResolver`](#trait-verificationtargetresolver)

**Function** [`create_verification_ledger_entries`](#function-create_verification_ledger_entries) · [`normalize_verification_network`](#function-normalize_verification_network)

## Function create_verification_ledger_entries

Resolve the configured RPC transport to a ledger entry reader.

`pub fn create_verification_ledger_entries(network: &VerificationNetwork) -> Result<LedgerEntries>` · [Source](../../../stellar-colibri-verify/src/providers/target.rs#L46)

## Struct DefaultVerificationTargetResolver

Handle in-memory modules locally and delegate deployed targets to Stellar RPC.

`pub struct DefaultVerificationTargetResolver(/* private fields */);` · [Source](../../../stellar-colibri-verify/src/providers/target.rs#L186)

[Default implementation](../../../stellar-colibri-verify/src/providers/target.rs#L198) selects `DefaultVerificationTargetResolver::new(None)`.

| Method | Behavior |
| --- | --- |
| [`pub fn new(network: Option<NormalizedVerificationNetwork>) -> Self`](../../../stellar-colibri-verify/src/providers/target.rs#L189) | Configure optional RPC access for deployed contracts and code hashes. |
| [`pub fn with_clock(self, clock: VerificationClock) -> Self`](../../../stellar-colibri-verify/src/providers/target.rs#L194) | Substitute the time source used to record target observations. |

**Conversions and other implementations**

- [`impl VerificationTargetResolver for DefaultVerificationTargetResolver`](../../../stellar-colibri-verify/src/providers/target.rs#L204)

## Function normalize_verification_network

Validate the network identity and prepare ledger access and report metadata.

`pub fn normalize_verification_network(network: impl Into<VerificationNetwork>) -> Result<NormalizedVerificationNetwork>` · [Source](../../../stellar-colibri-verify/src/providers/target.rs#L65)

## Struct NormalizedVerificationNetwork

Ledger reader and network description shared by deployed target resolvers.

`pub struct NormalizedVerificationNetwork` · [Source](../../../stellar-colibri-verify/src/providers/target.rs#L39)

| Public field | Behavior |
| --- | --- |
| [`ledger_entries: LedgerEntries`](../../../stellar-colibri-verify/src/providers/target.rs#L41) | Typed contract instance and code lookup. |
| [`evidence: VerificationNetworkEvidence`](../../../stellar-colibri-verify/src/providers/target.rs#L43) | Network identity and endpoint information suitable for evidence. |

## Enum ResolvedVerificationTarget

Target material with its resolution evidence.

`pub enum ResolvedVerificationTarget` · [Source](../../../stellar-colibri-verify/src/providers/target.rs#L116)

| Variant and payload | Behavior |
| --- | --- |
| [`Wasm { wasm: Arc<[u8]>, evidence: VerificationTargetEvidence }`](../../../stellar-colibri-verify/src/providers/target.rs#L118) | A Wasm module that can be compared to a rebuilt artifact. `wasm` Exact target bytes. `evidence` Resolution details including applicable ledger observations. |
| [`StellarAssetContract { evidence: VerificationTargetEvidence }`](../../../stellar-colibri-verify/src/providers/target.rs#L125) | Built-in Stellar asset contract without a Wasm artifact. `evidence` Resolution details including applicable ledger observations. |

| Method | Behavior |
| --- | --- |
| [`pub fn evidence(&self) -> &VerificationTargetEvidence`](../../../stellar-colibri-verify/src/providers/target.rs#L132) | Borrow the resolution record for either target kind. |
| [`pub fn wasm(&self) -> Option<&[u8]>`](../../../stellar-colibri-verify/src/providers/target.rs#L138) | Borrow module bytes when available. |
| [`pub fn from_wasm(wasm: impl Into<Arc<[u8]>>, label: Option<String>, time: String) -> Self`](../../../stellar-colibri-verify/src/providers/target.rs#L145) | Measure a caller-provided module and record its label and timestamp. |

## Struct StellarVerificationTargetResolver

Resolve a deployed target using Stellar RPC.

`pub struct StellarVerificationTargetResolver` · [Source](../../../stellar-colibri-verify/src/providers/target.rs#L165)

| Method | Behavior |
| --- | --- |
| [`pub fn new(network: Option<NormalizedVerificationNetwork>) -> Self`](../../../stellar-colibri-verify/src/providers/target.rs#L171) | Configure ledger lookup for deployed targets. |
| [`pub fn with_clock(self, clock: VerificationClock) -> Self`](../../../stellar-colibri-verify/src/providers/target.rs#L179) | Substitute the time source used to record target observations. |

**Conversions and other implementations**

- [`impl VerificationTargetResolver for StellarVerificationTargetResolver`](../../../stellar-colibri-verify/src/providers/target.rs#L300)

## Enum VerificationNetwork

Exclusive alternatives prevent a second endpoint from overriding the chosen ledger.

`pub enum VerificationNetwork` · [Source](../../../stellar-colibri-verify/src/providers/target.rs#L12)

| Variant and payload | Behavior |
| --- | --- |
| [`NetworkConfig(NetworkConfig)`](../../../stellar-colibri-verify/src/providers/target.rs#L14) | Reuse an SDK network configuration. |
| [`Rpc { rpc: RpcClient, network_passphrase: String }`](../../../stellar-colibri-verify/src/providers/target.rs#L16) | Reuse a caller-supplied RPC client. `rpc` RPC client for contract instance and code lookups. `network_passphrase` Stellar network identity to record in the report. |
| [`RpcUrl { rpc_url: String, network_passphrase: String, allow_http: bool }`](../../../stellar-colibri-verify/src/providers/target.rs#L23) | Construct the ledger reader from a specific RPC endpoint. `rpc_url` Absolute URL of the Stellar RPC server. `network_passphrase` Stellar network identity to record in the report. `allow_http` Explicitly permit a non-TLS endpoint for local use. |

**Conversions and other implementations**

- [`impl From<NetworkConfig> for VerificationNetwork`](../../../stellar-colibri-verify/src/providers/target.rs#L32)

## Trait VerificationTargetResolver

Find verification targets and record where the bytes were observed.

`pub trait VerificationTargetResolver: Send + Sync` · [Source](../../../stellar-colibri-verify/src/providers/target.rs#L110)

| Method | Behavior |
| --- | --- |
| [`async fn resolve(&self, target: &VerificationTarget) -> Result<ResolvedVerificationTarget>`](../../../stellar-colibri-verify/src/providers/target.rs#L112) | Resolve a target into Wasm or a built-in asset contract. |

**Available implementations**

- [`impl VerificationTargetResolver for DefaultVerificationTargetResolver`](../../../stellar-colibri-verify/src/providers/target.rs#L204)
- [`impl VerificationTargetResolver for StellarVerificationTargetResolver`](../../../stellar-colibri-verify/src/providers/target.rs#L300)
