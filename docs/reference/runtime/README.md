# stellar_colibri

[API reference](../README.md) · [Install the SDK and run a local program](../../guides/start.md)

Import this crate as `stellar_colibri`. Select a module for its complete signatures. The re-exports below are shorter paths to those same definitions.

## Modules

| Module | Purpose |
| --- | --- |
| [`account`](account.md) | Native Stellar accounts with optional keypair ownership. |
| [`amount`](amount.md) | Exact decimal inputs and classic Stellar amounts. |
| [`asset`](asset.md) | Classic assets, the canonical SEP-11 wire representation, SEP-41 tokens and the built-in Stellar Asset Contract (SAC). |
| [`auth`](auth.md) | Authorization entries, signature inspection and classic threshold rules. |
| [`claimable_balance`](claimable-balance.md) | Ledger-close time predicates and claimable balance operations. |
| [`client`](client.md) | Share a network identity and reusable RPC and HTTP transports between workflows. |
| [`contract`](contract.md) | Deploy, load and call Soroban contracts. A client can start with an ID, bytecode, an uploaded hash, or an external executable reference. Explicit refreshes replace the last verified snapshot only after every read and ABI decoding step succeeds. |
| [`error`](error.md) | Stable, inspectable failures for core, plugins and application extensions. |
| [`event`](event.md) | RPC and ledger-close events. Keep the original values for exact wire-type checks, use the parsed projection for inspection, or decode a known event schema. |
| [`friendbot`](friendbot.md) | Fund a test account and optionally wait until RPC can read it. |
| [`helpers`](helpers.md) | Common input validation and protocol derivations. |
| [`http`](http.md) | Injectable HTTP I/O for RPC, Friendbot, TOML discovery and WebAuth. Redirects are disabled so credentials cannot be replayed to a different host. All response bodies are bounded while streaming, including chunked responses. |
| [`identicon`](identicon.md) | Deterministic 7 by 7 Stellar identicons. Account and contract addresses with the same payload have the same icon. An icon is not an identity check. |
| [`interface`](interface.md) | Structural conformance and independent SEP-47 metadata claims. |
| [`ledger`](ledger.md) | Read classic and Soroban ledger entries with canonical XDR keys, observed ledger numbers and typed values. |
| [`ledger_parser`](ledger-parser.md) | Lazy RPC ledger parsing with borrowed transaction and operation views. |
| [`markets`](markets.md) | Exact exchange prices, order book operations and constant-product pools. |
| [`memoize`](memoize.md) | Instance-owned caches for successful results, with per-call policy resolution. |
| [`network`](network.md) | Network identity and endpoints. The passphrase determines the signature domain. |
| [`pipelines`](pipelines.md) | Named, composable transaction pipelines. Use the client shortcuts for a single call. For customization, replace a typed field in `pipeline.steps` with a decorated Convee step or use `Pipeline::with_plugin`. A fresh context isolates each call. Use `Pipeline::context` and `Pipeline::run_with` to keep a trace. |
| [`plugins`](plugins.md) | Optional pipeline behaviors and standalone decision functions. |
| [`processes`](processes.md) | Independently callable transaction processes. The pipeline layer composes these same functions, so custom workflows can reuse any subset. |
| [`resources`](resources.md) | Explicit Soroban limits and network-priced resource padding. |
| [`rpc`](rpc.md) | Stellar JSON-RPC transport. Callers can replace the HTTP layer or implement `RpcTransport` to handle named operations directly. |
| [`sep1`](sep1.md) | SEP-1 discovery for issuers, validators, currencies and web authentication. |
| [`signer`](signer.md) | Independent signing capabilities for local keys and external providers. |
| [`spec`](spec.md) | Contract specifications from Wasm or XDR, checked dynamically or through generated Rust types. Reading a spec never instantiates or executes a guest. |
| [`sponsorship`](sponsorship.md) | Explicit begin/end sponsorship blocks. Nested operation sources remain untouched. |
| [`steps`](steps.md) | Named Convee steps for composing or replacing one part of a transaction workflow. All are awaitable and use the original `ColibriError` as their domain error. |
| [`streamer`](streamer.md) | Sequential live, archival and automatic RPC streams. |
| [`strkey`](strkey.md) | Stellar addresses, signer identities and checksum-aware StrKey validation. |
| [`toid`](toid.md) | Historical Stellar RPC operation IDs and one-based SEP-35 IDs. |
| [`transaction`](transaction.md) | Transaction construction, resource assembly and fee policies. |
| [`validation`](validation.md) | Shape checks for untyped inputs. Use the typed constructors to validate checksums, numeric ranges and network configuration before signing. |
| [`values`](values.md) | Soroban ABI values, native Rust codecs and lossless map access. |
| [`webauth`](webauth.md) | SEP-10 and SEP-45 authentication for applications and wallet backends. |
| [`wire`](wire.md) | Bounded XDR codecs. Explicit limits prevent unbounded reads from a server. |

## On this page

**Function** [`hash`](#function-hash)

**Import** [`AccountId`](#import-accountid) · [`Address`](#import-address) · [`Asset`](#import-asset) · [`async_trait`](#import-async_trait) · [`ContractId`](#import-contractid) · [`convee`](#import-convee) · [`MuxedAccount`](#import-muxedaccount) · [`ScVal`](#import-scval) · [`StrKey`](#import-strkey) · [`xdr`](#import-xdr)

## Re-exports

| Also available here | Definition |
| --- | --- |
| `Account` | [`stellar_colibri::account::Account`](account.md#trait-account) |
| `Amount` | [`stellar_colibri::amount::Amount`](amount.md#struct-amount) |
| `assemble_transaction` | [`stellar_colibri::transaction::assemble_transaction`](transaction.md#function-assemble_transaction) |
| `Assembly` | [`stellar_colibri::transaction::Assembly`](transaction.md#struct-assembly) |
| `AuthEntrySigner` | [`stellar_colibri::signer::AuthEntrySigner`](signer.md#trait-authentrysigner) |
| `BoundMethod` | [`stellar_colibri::contract::BoundMethod`](contract.md#struct-boundmethod) |
| `build_transaction` | [`stellar_colibri::transaction::build_transaction`](transaction.md#function-build_transaction) |
| `Bytes` | [`stellar_colibri::values::Bytes`](values.md#struct-bytes) |
| `calculate_contract_id` | [`stellar_colibri::helpers::calculate_contract_id`](helpers.md#function-calculate_contract_id) |
| `ClassicInvocation` | [`stellar_colibri::asset::ClassicInvocation`](asset.md#struct-classicinvocation) |
| `ClassicOutcome` | [`stellar_colibri::processes::ClassicOutcome`](processes.md#struct-classicoutcome) |
| `ClassicTransactionPipeline` | [`stellar_colibri::pipelines::ClassicTransactionPipeline`](pipelines.md#type-alias-classictransactionpipeline) |
| `Client` | [`stellar_colibri::client::Client`](client.md#struct-client) |
| `ColibriError` | [`stellar_colibri::error::ColibriError`](error.md#struct-colibrierror) |
| `Contract` | [`stellar_colibri::contract::Contract`](contract.md#struct-contract) |
| `ContractAuth` | [`stellar_colibri::webauth::sep45::ContractAuth`](webauth-sep45.md#struct-contractauth) |
| `ContractCall` | [`stellar_colibri::contract::ContractCall`](contract.md#struct-contractcall) |
| `ContractSource` | [`stellar_colibri::contract::ContractSource`](contract.md#enum-contractsource) |
| `DeployOptions` | [`stellar_colibri::contract::DeployOptions`](contract.md#struct-deployoptions) |
| `EnvelopeSigner` | [`stellar_colibri::signer::EnvelopeSigner`](signer.md#trait-envelopesigner) |
| `ErrorCode` | [`stellar_colibri::error::ErrorCode`](error.md#struct-errorcode) |
| `Event` | [`stellar_colibri::event::Event`](event.md#struct-event) |
| `EventFilter` | [`stellar_colibri::event::EventFilter`](event.md#struct-eventfilter) |
| `EventId` | [`stellar_colibri::event::EventId`](event.md#struct-eventid) |
| `EventSchema` | [`stellar_colibri::event::EventSchema`](event.md#struct-eventschema) |
| `EventType` | [`stellar_colibri::event::EventType`](event.md#enum-eventtype) |
| `Friendbot` | [`stellar_colibri::friendbot::Friendbot`](friendbot.md#struct-friendbot) |
| `from_decimals` | [`stellar_colibri::amount::from_decimals`](amount.md#function-from_decimals) |
| `generate_random_salt` | [`stellar_colibri::helpers::generate_random_salt`](helpers.md#function-generate_random_salt) |
| `Identicon` | [`stellar_colibri::identicon::Identicon`](identicon.md#struct-identicon) |
| `identicon_svg` | [`stellar_colibri::identicon::identicon_svg`](identicon.md#function-identicon_svg) |
| `IdenticonOptions` | [`stellar_colibri::identicon::IdenticonOptions`](identicon.md#struct-identiconoptions) |
| `initialize_with_friendbot` | [`stellar_colibri::friendbot::initialize_with_friendbot`](friendbot.md#function-initialize_with_friendbot) |
| `InterfaceAnalysis` | [`stellar_colibri::interface::InterfaceAnalysis`](interface.md#struct-interfaceanalysis) |
| `Invocation` | [`stellar_colibri::contract::Invocation`](contract.md#struct-invocation) |
| `InvokeContractPipeline` | [`stellar_colibri::pipelines::InvokeContractPipeline`](pipelines.md#type-alias-invokecontractpipeline) |
| `Ledger` | [`stellar_colibri::ledger_parser::Ledger`](ledger-parser.md#struct-ledger) |
| `LedgerEntries` | [`stellar_colibri::ledger::LedgerEntries`](ledger.md#struct-ledgerentries) |
| `LedgerOperation` | [`stellar_colibri::ledger_parser::LedgerOperation`](ledger-parser.md#struct-ledgeroperation) |
| `LedgerTransaction` | [`stellar_colibri::ledger_parser::LedgerTransaction`](ledger-parser.md#struct-ledgertransaction) |
| `LedgerValidity` | [`stellar_colibri::processes::LedgerValidity`](processes.md#enum-ledgervalidity) |
| `LocalSigner` | [`stellar_colibri::signer::LocalSigner`](signer.md#struct-localsigner) |
| `MessageSigner` | [`stellar_colibri::signer::MessageSigner`](signer.md#trait-messagesigner) |
| `MethodInput` | [`stellar_colibri::contract::MethodInput`](contract.md#trait-methodinput) |
| `NativeAccount` | [`stellar_colibri::account::NativeAccount`](account.md#struct-nativeaccount) |
| `NativeLiquidityPool` | [`stellar_colibri::markets::NativeLiquidityPool`](markets.md#struct-nativeliquiditypool) |
| `NetworkConfig` | [`stellar_colibri::network::NetworkConfig`](network.md#struct-networkconfig) |
| `NetworkType` | [`stellar_colibri::network::NetworkType`](network.md#enum-networktype) |
| `parse_classic_transaction_outcome` | [`stellar_colibri::processes::parse_classic_transaction_outcome`](processes.md#function-parse_classic_transaction_outcome) |
| `predicates` | [`stellar_colibri::claimable_balance`](claimable-balance.md) |
| `read_contract` | [`stellar_colibri::contract::read_contract`](contract.md#function-read_contract) |
| `ReadFromContractInput` | [`stellar_colibri::pipelines::ReadFromContractInput`](pipelines.md#struct-readfromcontractinput) |
| `ReadFromContractPipeline` | [`stellar_colibri::pipelines::ReadFromContractPipeline`](pipelines.md#type-alias-readfromcontractpipeline) |
| `Result` | [`stellar_colibri::error::Result`](error.md#type-alias-result) |
| `RpcClient` | [`stellar_colibri::rpc::RpcClient`](rpc.md#struct-rpcclient) |
| `RpcStreamer` | [`stellar_colibri::streamer::RpcStreamer`](streamer.md#struct-rpcstreamer) |
| `Sdex` | [`stellar_colibri::markets::Sdex`](markets.md#struct-sdex) |
| `send_transaction` | [`stellar_colibri::processes::send_transaction`](processes.md#function-send_transaction) |
| `SendOptions` | [`stellar_colibri::processes::SendOptions`](processes.md#struct-sendoptions) |
| `Sep10Client` | [`stellar_colibri::webauth::sep10::Sep10Client`](webauth-sep10.md#struct-sep10client) |
| `Sep35OperationId` | [`stellar_colibri::toid::Sep35OperationId`](toid.md#struct-sep35operationid) |
| `Sep41TokenContract` | [`stellar_colibri::asset::Sep41TokenContract`](asset.md#struct-sep41tokencontract) |
| `Sep45Client` | [`stellar_colibri::webauth::sep45::Sep45Client`](webauth-sep45.md#struct-sep45client) |
| `sign_auth_entries` | [`stellar_colibri::processes::sign_auth_entries`](processes.md#function-sign_auth_entries) |
| `sign_envelope` | [`stellar_colibri::processes::sign_envelope`](processes.md#function-sign_envelope) |
| `Signers` | [`stellar_colibri::signer::Signers`](signer.md#struct-signers) |
| `simulate_transaction` | [`stellar_colibri::processes::simulate_transaction`](processes.md#function-simulate_transaction) |
| `Simulation` | [`stellar_colibri::processes::Simulation`](processes.md#struct-simulation) |
| `SorobanValue` | [`stellar_colibri::values::SorobanValue`](values.md#trait-sorobanvalue) |
| `Spec` | [`stellar_colibri::spec::Spec`](spec.md#struct-spec) |
| `StandardInspection` | [`stellar_colibri::interface::StandardInspection`](interface.md#struct-standardinspection) |
| `StandardProvider` | [`stellar_colibri::interface::StandardProvider`](interface.md#struct-standardprovider) |
| `standards` | [`stellar_colibri::interface::standards`](interface-standards.md) |
| `StellarAsset` | [`stellar_colibri::asset::StellarAsset`](asset.md#struct-stellarasset) |
| `StellarAssetContract` | [`stellar_colibri::asset::StellarAssetContract`](asset.md#struct-stellarassetcontract) |
| `StellarPrice` | [`stellar_colibri::markets::StellarPrice`](markets.md#struct-stellarprice) |
| `StellarToml` | [`stellar_colibri::sep1::StellarToml`](sep1.md#struct-stellartoml) |
| `StreamedOperation` | [`stellar_colibri::streamer::StreamedOperation`](streamer.md#struct-streamedoperation) |
| `StreamedTransaction` | [`stellar_colibri::streamer::StreamedTransaction`](streamer.md#struct-streamedtransaction) |
| `StrKeyType` | [`stellar_colibri::strkey::StrKeyType`](strkey.md#enum-strkeytype) |
| `Submission` | [`stellar_colibri::processes::Submission`](processes.md#struct-submission) |
| `Symbol` | [`stellar_colibri::values::Symbol`](values.md#struct-symbol) |
| `to_decimals` | [`stellar_colibri::amount::to_decimals`](amount.md#function-to_decimals) |
| `Toid` | [`stellar_colibri::toid::Toid`](toid.md#struct-toid) |
| `TransactionBuilder` | [`stellar_colibri::transaction::TransactionBuilder`](transaction.md#struct-transactionbuilder) |
| `TransactionConfig` | [`stellar_colibri::pipelines::TransactionConfig`](pipelines.md#struct-transactionconfig) |
| `TransactionFee` | [`stellar_colibri::transaction::TransactionFee`](transaction.md#enum-transactionfee) |
| `TransactionInput` | [`stellar_colibri::pipelines::TransactionInput`](pipelines.md#struct-transactioninput) |
| `TransactionPlugin` | [`stellar_colibri::pipelines::TransactionPlugin`](pipelines.md#trait-transactionplugin) |
| `TransactionPreconditions` | [`stellar_colibri::transaction::TransactionPreconditions`](transaction.md#struct-transactionpreconditions) |
| `TransactionResources` | [`stellar_colibri::resources::TransactionResources`](resources.md#struct-transactionresources) |
| `WebAuthClient` | [`stellar_colibri::webauth::WebAuthClient`](webauth.md#struct-webauthclient) |
| `WebAuthToken` | [`stellar_colibri::webauth::WebAuthToken`](webauth.md#struct-webauthtoken) |
| `wrap_fee_bump` | [`stellar_colibri::transaction::wrap_fee_bump`](transaction.md#function-wrap_fee_bump) |
| `wrap_sponsorship` | [`stellar_colibri::sponsorship::wrap_sponsorship`](sponsorship.md#function-wrap_sponsorship) |

## Import AccountId

An Ed25519 account ID in XDR. Use this for an unmuxed account key. Imported from `strkey::AccountId`. [Import](../../../stellar-colibri/src/lib.rs#L24)

## Import Address

Soroban account or contract address in XDR. Check its discriminant before extracting an ID. Imported from `strkey::Address`. [Import](../../../stellar-colibri/src/lib.rs#L24)

## Import Asset

Classic asset union for native XLM and issued credit assets. Imported from `xdr::Asset`. [Import](../../../stellar-colibri/src/lib.rs#L78)

## Import async_trait

Attribute for implementing asynchronous provider traits used through trait objects. Imported from `async_trait::async_trait`. [Import](../../../stellar-colibri/src/lib.rs#L6)

## Import ContractId

A 32-byte contract identity. A code hash identifies different data. Imported from `strkey::ContractId`. [Import](../../../stellar-colibri/src/lib.rs#L24)

## Import convee

The pipeline engine used by the SDK. Import its step and plugin builders here. Imported from `convee`. [Import](../../../stellar-colibri/src/lib.rs#L7)

## Function hash

Calculate a SHA-256 digest, as used for network, transaction and contract IDs.

`pub fn hash(data: impl AsRef<[u8]>) -> [u8; 32]` · [Source](../../../stellar-colibri/src/lib.rs#L15)

## Import MuxedAccount

Transaction source or destination that can carry a routing ID. Imported from `strkey::MuxedAccount`. [Import](../../../stellar-colibri/src/lib.rs#L24)

## Import ScVal

The tagged XDR value passed across a Soroban contract boundary. Imported from `values::ScVal`. [Import](../../../stellar-colibri/src/lib.rs#L32)

## Import StrKey

Parse the encoded key and match the resulting address or signer variant. Imported from `strkey::StrKey`. [Import](../../../stellar-colibri/src/lib.rs#L24)

## Import xdr

The protocol types used in SDK signatures. Use this module to keep wire types compatible. Imported from `stellar_xdr`. [Import](../../../stellar-colibri/src/lib.rs#L8)
