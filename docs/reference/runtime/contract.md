# stellar_colibri::contract

[API reference](../README.md) · [Read, simulate and invoke a contract](../../guides/contracts.md)

Deploy, load and call Soroban contracts. A client can start with an ID, bytecode, an uploaded hash, or an external executable reference. Explicit refreshes replace the last verified snapshot only after every read and ABI decoding step succeeds.

## Modules

| Module | Purpose |
| --- | --- |
| [`events`](contract-events.md) | Decode declared Soroban events using an immutable contract ABI. An event may conform to more than one declaration, including distinct names. Select a specific occurrence to disambiguate. The wire event remains borrowed. |

## On this page

**Struct** [`BoundMethod`](#struct-boundmethod) · [`Contract`](#struct-contract) · [`ContractCall`](#struct-contractcall) · [`ContractSources`](#struct-contractsources) · [`DeployOptions`](#struct-deployoptions) · [`Invocation`](#struct-invocation) · [`InvocationDecodeError`](#struct-invocationdecodeerror) · [`LoadedContractSnapshot`](#struct-loadedcontractsnapshot)

**Enum** [`ConstructorArgs`](#enum-constructorargs) · [`ContractSource`](#enum-contractsource) · [`ErrorScope`](#enum-errorscope)

**Trait** [`MethodInput`](#trait-methodinput)

**Function** [`deployment_source`](#function-deployment_source) · [`read_contract`](#function-read_contract) · [`upload_operation`](#function-upload_operation)

## Re-exports

| Also available here | Definition |
| --- | --- |
| `ContractEventDefinition` | [`stellar_colibri::contract::events::ContractEventDefinition`](contract-events.md#struct-contracteventdefinition) |
| `ContractEventOptions` | [`stellar_colibri::contract::events::ContractEventOptions`](contract-events.md#struct-contracteventoptions) |
| `ContractEventRegistry` | [`stellar_colibri::contract::events::ContractEventRegistry`](contract-events.md#struct-contracteventregistry) |
| `DecodedEvent` | [`stellar_colibri::contract::events::DecodedEvent`](contract-events.md#struct-decodedevent) |

## Struct BoundMethod

An encoded contract call, independent of how it will be executed. No RPC runs until `read`, `invoke` or a raw equivalent is awaited.

`pub struct BoundMethod<'a, T>` · [Source](../../../stellar-colibri/src/contract/method.rs#L19)

| Method | Behavior |
| --- | --- |
| [`pub fn name(&self) -> &'static str`](../../../stellar-colibri/src/contract/method.rs#L43) | Original method symbol even if encoding the call failed. |
| [`pub fn source(self, source: impl Into<MuxedAccount>) -> Self`](../../../stellar-colibri/src/contract/method.rs#L47) | Override the operation source independently of the transaction source. |
| [`pub fn with_auth(self, entries: Vec<SorobanAuthorizationEntry>) -> Self`](../../../stellar-colibri/src/contract/method.rs#L52) | Attach a preexisting list of address authorizations. |
| [`pub fn call(self) -> Result<ContractCall>`](../../../stellar-colibri/src/contract/method.rs#L57) | Consume the binding and return the prepared call or its encoding failure. |
| [`pub fn operation(self) -> Result<Operation>`](../../../stellar-colibri/src/contract/method.rs#L61) | Extract a host-function operation for composing a transaction offline. |
| [`pub async fn read_raw(self) -> Result<ScVal>`](../../../stellar-colibri/src/contract/method.rs#L65) | Run the simulation and return the original Soroban value. |
| [`pub async fn read(self) -> Result<T>`](../../../stellar-colibri/src/contract/method.rs#L69) | Simulate and decode the result using this method’s associated output type. |
| [`pub async fn invoke_raw(self, config: TransactionConfig) -> Result<Submission>`](../../../stellar-colibri/src/contract/method.rs#L75) | Sign and submit the prepared call, retaining the raw receipt. |
| [`pub async fn invoke(self, config: TransactionConfig) -> Result<Invocation<T>>`](../../../stellar-colibri/src/contract/method.rs#L79) | Submit and decode the confirmed return value while preserving the receipt. |
| [`pub fn decode(&self, submission: Submission) -> Result<Invocation<T>>`](../../../stellar-colibri/src/contract/method.rs#L86) | Decode a previous receipt. Does not submit another transaction. |

## Enum ConstructorArgs

Constructor arguments for a create-contract-v2 operation.

`pub enum ConstructorArgs` · [Source](../../../stellar-colibri/src/contract/deploy.rs#L6)

[Default implementation](../../../stellar-colibri/src/contract/deploy.rs#L5) selects `ConstructorArgs::None`.

| Variant and payload | Behavior |
| --- | --- |
| [`None`](../../../stellar-colibri/src/contract/deploy.rs#L9) | Send an empty argument vector. |
| [`Raw(Vec<ScVal>)`](../../../stellar-colibri/src/contract/deploy.rs#L11) | Supply already encoded positional Soroban values. |
| [`Named(Value)`](../../../stellar-colibri/src/contract/deploy.rs#L13) | Encode named arguments using the spec’s `__constructor` declaration. |

## Struct Contract

Contract handle with independently configurable simulation and submission pipelines.

`pub struct Contract` · [Source](../../../stellar-colibri/src/contract/mod.rs#L74)

| Public field | Behavior |
| --- | --- |
| [`read_pipe: ReadFromContractPipeline`](../../../stellar-colibri/src/contract/mod.rs#L77) | Simulation path for read calls. |
| [`invoke_pipe: InvokeContractPipeline`](../../../stellar-colibri/src/contract/mod.rs#L79) | Signed path for writes, code upload and deployment. |

| Method | Behavior |
| --- | --- |
| [`pub fn call(&self, method: &str, args: Vec<ScVal>) -> Result<ContractCall>`](../../../stellar-colibri/src/contract/calls.rs#L153) | Create an unsent call using positional protocol values. |
| [`pub fn encode_call(&self, method: &str, args: &Value) -> Result<ContractCall>`](../../../stellar-colibri/src/contract/calls.rs#L157) | Encode named arguments against the current spec and prepare a call. |
| [`pub async fn read_raw(&self, method: &str, args: Vec<ScVal>) -> Result<ScVal>`](../../../stellar-colibri/src/contract/calls.rs#L163) | Simulate positionally encoded arguments without requiring a local ABI. |
| [`pub async fn read_as<T: SorobanValue>(&self, method: &str, args: Vec<ScVal>) -> Result<T>`](../../../stellar-colibri/src/contract/calls.rs#L167) | Simulate positional arguments and decode to `T` without a local spec. |
| [`pub async fn read(&self, method: &str, args: &Value) -> Result<Value>`](../../../stellar-colibri/src/contract/calls.rs#L174) | Use the configured spec for both named argument encoding and simulated result decoding. |
| [`pub async fn invoke_raw(&self, method: &str, args: Vec<ScVal>, config: TransactionConfig) -> Result<Submission>`](../../../stellar-colibri/src/contract/calls.rs#L178) | Submit positional Soroban arguments and return the confirmed receipt. |
| [`pub async fn invoke_as<T: SorobanValue>(&self, method: &str, args: Vec<ScVal>, config: TransactionConfig) -> Result<Invocation<T>>`](../../../stellar-colibri/src/contract/calls.rs#L189) | Submit positional arguments and decode the optional result into a native type. |
| [`pub async fn invoke(&self, method: &str, args: &Value, config: TransactionConfig) -> Result<Submission>`](../../../stellar-colibri/src/contract/calls.rs#L200) | Encode named arguments against the loaded spec and submit a signed transaction. |
| [`pub fn decode_invocation_result(&self, method: &str, submission: Submission) -> Result<Invocation<Value>>`](../../../stellar-colibri/src/contract/calls.rs#L211) | Decode a previous receipt using the current spec, without making another request. |
| [`pub async fn upload_wasm(&mut self, config: TransactionConfig) -> Result<Submission>`](../../../stellar-colibri/src/contract/deploy.rs#L68) | Upload local code and store its hash from the confirmed result. |
| [`pub fn deploy_operation(&self, source: &MuxedAccount, options: DeployOptions) -> Result<Operation>`](../../../stellar-colibri/src/contract/deploy.rs#L103) | Construct a create-contract-v2 operation for the current code hash or external reference. |
| [`pub async fn deploy(&mut self, config: TransactionConfig, options: DeployOptions) -> Result<Submission>`](../../../stellar-colibri/src/contract/deploy.rs#L123) | Deployment binds the returned contract ID only after confirmation. |
| [`pub fn events(&self) -> Result<Arc<ContractEventRegistry>>`](../../../stellar-colibri/src/contract/events/mod.rs#L118) | Take a cheap, stable snapshot of the declared events. Updating the spec or binding invalidates the cache without changing an existing snapshot. |
| [`pub async fn load_events(&mut self) -> Result<Arc<ContractEventRegistry>>`](../../../stellar-colibri/src/contract/events/mod.rs#L134) | Ensure a contract spec is loaded and return its shared declaration registry. |
| [`pub async fn code(&self) -> Result<Entry<ContractCodeEntry>>`](../../../stellar-colibri/src/contract/load.rs#L86) | Resolve the current executable and fetch its code entry without updating the handle. |
| [`pub fn load_spec_from_wasm(&mut self) -> Result<&Spec>`](../../../stellar-colibri/src/contract/load.rs#L90) | Replace the spec from the retained local Wasm after successful decoding. |
| [`pub async fn load_spec_from_network(&mut self) -> Result<&Spec>`](../../../stellar-colibri/src/contract/load.rs#L96) | Resolve and hash-check the latest Wasm before atomically replacing the loaded state. Existing state survives a failed refresh. |
| [`pub async fn ensure_spec(&mut self) -> Result<&Spec>`](../../../stellar-colibri/src/contract/load.rs#L109) | Reuse a supplied spec or load one, preferring available local Wasm. |
| [`pub async fn load_contract_errors(&mut self, scope: impl Into<ErrorScope>) -> Result<ContractErrorMap>`](../../../stellar-colibri/src/contract/load.rs#L120) | Load the contract’s error definitions and install a matcher on both pipelines. |
| [`pub fn install_error_map(&mut self, scope: impl Into<ErrorScope>, errors: ContractErrorMap) -> Result<()>`](../../../stellar-colibri/src/contract/load.rs#L141) | Install prepared or customized messages without loading metadata. A caller-installed matcher on either pipeline retains ownership. |
| [`pub fn method<I: MethodInput>(&self, input: &I) -> BoundMethod<'_, I::Output>`](../../../stellar-colibri/src/contract/method.rs#L28) | Create an offline call from a statically typed binding or a user implementation. Check the selected ABI before forwarding raw inputs. |
| [`pub fn new(client: Client, source: ContractSource) -> Self`](../../../stellar-colibri/src/contract/mod.rs#L117) | Bind a client to one source. Construction performs no network I/O. |
| [`pub fn from_network(network: NetworkConfig, source: ContractSource) -> Result<Self>`](../../../stellar-colibri/src/contract/mod.rs#L139) | Require a passphrase and RPC endpoint before creating the contract client. |
| [`pub fn from_wasm(client: Client, bytes: impl AsRef<[u8]>) -> Self`](../../../stellar-colibri/src/contract/mod.rs#L149) | Retain a copy of local Wasm for later inspection or upload. |
| [`pub fn from_address(client: Client, address: &str) -> Result<Self>`](../../../stellar-colibri/src/contract/mod.rs#L153) | Parse a C address and bind it without a network read. |
| [`pub fn with_spec(self, spec: Spec) -> Self`](../../../stellar-colibri/src/contract/mod.rs#L162) | Return the handle with a supplied spec, replacing any previous spec and cached event registry. |
| [`pub fn set_spec(&mut self, spec: Spec) -> Result<()>`](../../../stellar-colibri/src/contract/mod.rs#L171) | Set the spec only if one has yet to be installed. |
| [`pub fn bind(&mut self, id: ContractId) -> Result<()>`](../../../stellar-colibri/src/contract/mod.rs#L179) | Bind a deployed address once, invalidating a previously unbound event registry. |
| [`pub fn client(&self) -> &Client`](../../../stellar-colibri/src/contract/mod.rs#L188) | Borrow the client shared by both pipelines. |
| [`pub fn id(&self) -> Result<&ContractId>`](../../../stellar-colibri/src/contract/mod.rs#L192) | Require a bound contract address. |
| [`pub fn spec(&self) -> Result<&Spec>`](../../../stellar-colibri/src/contract/mod.rs#L199) | Borrow the loaded or supplied spec without initiating a fetch. |
| [`pub fn wasm(&self) -> Result<&[u8]>`](../../../stellar-colibri/src/contract/mod.rs#L203) | Require locally retained contract bytes. |
| [`pub fn wasm_hash(&self) -> Result<&Hash>`](../../../stellar-colibri/src/contract/mod.rs#L207) | Require a supplied, confirmed or resolved Wasm hash. |
| [`pub fn external_ref(&self) -> Result<&ContractExecutableExternalRef>`](../../../stellar-colibri/src/contract/mod.rs#L211) | Borrow the explicitly configured owner and executable tag. |
| [`pub fn loaded_snapshot(&self) -> Option<&LoadedContractSnapshot>`](../../../stellar-colibri/src/contract/mod.rs#L217) | Inspect the most recent successful spec refresh from the network. |
| [`pub fn metadata(&self) -> Result<ContractMetadata>`](../../../stellar-colibri/src/contract/mod.rs#L221) | Decode the metadata sections of locally retained code. |
| [`pub fn sep_claims(&self) -> Result<SepClaimAnalysis>`](../../../stellar-colibri/src/contract/mod.rs#L225) | Analyze standards claimed by the contract metadata. |
| [`pub fn claims_sep(&self, sep: u64) -> Result<bool>`](../../../stellar-colibri/src/contract/mod.rs#L229) | Test a standards claim independently of ABI conformance. |
| [`pub fn footprint(&self) -> Result<LedgerKeyContractData>`](../../../stellar-colibri/src/contract/mod.rs#L233) | Construct the instance’s ledger key from its bound contract ID. |
| [`pub async fn ledger_entry(&self, key: ScVal, durability: ContractDataDurability) -> Result<Entry<ContractDataEntry>>`](../../../stellar-colibri/src/contract/mod.rs#L237) | Read a storage value by key and durability at this contract’s address. |
| [`pub async fn instance(&self) -> Result<Entry<ContractDataEntry>>`](../../../stellar-colibri/src/contract/mod.rs#L248) | Read the validated contract instance or report a missing deployment. |
| [`pub fn analyze_interface(&self, standard: &StandardProvider) -> Result<InterfaceAnalysis>`](../../../stellar-colibri/src/interface/mod.rs#L225) | Compare a loaded specification or local Wasm against a standard without a network request. |
| [`pub fn matches_interface(&self, standard: &StandardProvider) -> Result<bool>`](../../../stellar-colibri/src/interface/mod.rs#L235) | Test whether this contract satisfies the specified interface. |
| [`pub fn inspect_standards(&self, standards: &[&StandardProvider]) -> Result<Vec<StandardInspection>>`](../../../stellar-colibri/src/interface/mod.rs#L239) | Inspect both the claims and the ABI from the same retained Wasm bytes. |

## Struct ContractCall

A call is independent of network I/O. Reuse its native operation with a custom pipeline or sign it later.

`pub struct ContractCall` · [Source](../../../stellar-colibri/src/contract/calls.rs#L6)

| Public field | Behavior |
| --- | --- |
| [`contract_id: ContractId`](../../../stellar-colibri/src/contract/calls.rs#L8) | Target contract address. |
| [`function: ScSymbol`](../../../stellar-colibri/src/contract/calls.rs#L10) | Exact contract function symbol. |
| [`args: VecM<ScVal>`](../../../stellar-colibri/src/contract/calls.rs#L12) | Positional Soroban arguments. |
| [`auth: VecM<SorobanAuthorizationEntry>`](../../../stellar-colibri/src/contract/calls.rs#L14) | Authorization entries to install on the host function. |
| [`source: Option<MuxedAccount>`](../../../stellar-colibri/src/contract/calls.rs#L16) | Optional operation source, independent of the transaction source. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(contract_id: ContractId, function: &str, args: Vec<ScVal>) -> Result<Self>`](../../../stellar-colibri/src/contract/calls.rs#L40) | Build a call from a contract ID, a bounded function name and positional arguments. |
| [`pub fn source(self, source: impl Into<MuxedAccount>) -> Self`](../../../stellar-colibri/src/contract/calls.rs#L52) | Set the source of the host-function operation. |
| [`pub fn with_auth(self, auth: Vec<SorobanAuthorizationEntry>) -> Result<Self>`](../../../stellar-colibri/src/contract/calls.rs#L57) | Replace the authorization list after checking its XDR length. |
| [`pub fn operation(self) -> Operation`](../../../stellar-colibri/src/contract/calls.rs#L68) | Consume the call and return a native host-function operation. |
| [`pub async fn read(self, pipeline: &ReadFromContractPipeline) -> Result<ScVal>`](../../../stellar-colibri/src/contract/calls.rs#L77) | Simulate this operation through the supplied pipeline and return its raw value. |
| [`pub async fn invoke(self, pipeline: &InvokeContractPipeline, config: TransactionConfig) -> Result<Submission>`](../../../stellar-colibri/src/contract/calls.rs#L81) | Submit through the supplied invocation pipeline and retain the confirmed receipt. |

## Enum ContractSource

Exactly one initial source. Additional observations can be obtained by explicitly loading or deploying.

`pub enum ContractSource` · [Source](../../../stellar-colibri/src/contract/mod.rs#L33)

| Variant and payload | Behavior |
| --- | --- |
| [`Id(ContractId)`](../../../stellar-colibri/src/contract/mod.rs#L35) | A deployed instance. Reads resolve its current executable when loading the spec. |
| [`Wasm(Arc<[u8]>)`](../../../stellar-colibri/src/contract/mod.rs#L37) | Local Wasm bytes ready for inspection or upload. |
| [`WasmHash(Hash)`](../../../stellar-colibri/src/contract/mod.rs#L39) | An existing network code entry identified by content hash. |
| [`ExternalRef(ContractExecutableExternalRef)`](../../../stellar-colibri/src/contract/mod.rs#L41) | An owner and tag whose current value resolves to a code hash. |

**Conversions and other implementations**

- [`impl TryFrom<ContractSources> for ContractSource`](../../../stellar-colibri/src/contract/mod.rs#L56)

## Struct ContractSources

Optional fields for adapters receiving an untyped configuration. Prefer `ContractSource` in native Rust.

`pub struct ContractSources` · [Source](../../../stellar-colibri/src/contract/mod.rs#L46)

[Default implementation](../../../stellar-colibri/src/contract/mod.rs#L45).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`contract_id: Option<String>`](../../../stellar-colibri/src/contract/mod.rs#L48) | `None` | Textual C address of a deployed contract. |
| [`wasm: Option<Vec<u8>>`](../../../stellar-colibri/src/contract/mod.rs#L50) | `None` | Original unencoded Wasm bytes. |
| [`wasm_hash: Option<String>`](../../../stellar-colibri/src/contract/mod.rs#L52) | `None` | Hexadecimal content hash. |
| [`external_ref: Option<ContractExecutableExternalRef>`](../../../stellar-colibri/src/contract/mod.rs#L54) | `None` | External executable owner and opaque tag. |

**Conversions and other implementations**

- [`impl TryFrom<ContractSources> for ContractSource`](../../../stellar-colibri/src/contract/mod.rs#L56)

## Function deployment_source

Convert a classic deployment source to an address while retaining a muxed ID.

`pub fn deployment_source(source: &MuxedAccount) -> ScAddress` · [Source](../../../stellar-colibri/src/contract/deploy.rs#L57)

## Struct DeployOptions

Optional deterministic salt and initialization arguments.

`pub struct DeployOptions` · [Source](../../../stellar-colibri/src/contract/deploy.rs#L17)

[Default implementation](../../../stellar-colibri/src/contract/deploy.rs#L16).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`args: ConstructorArgs`](../../../stellar-colibri/src/contract/deploy.rs#L21) | `ConstructorArgs::default()` | Arguments passed once to the deployed contract’s constructor. |
| [`salt: Option<[u8; 32]>`](../../../stellar-colibri/src/contract/deploy.rs#L19) | `None` | Caller-supplied salt. Omission selects a fresh random value. |

| Method | Behavior |
| --- | --- |
| [`pub fn salt(self, salt: [u8; 32]) -> Self`](../../../stellar-colibri/src/contract/deploy.rs#L26) | Choose the exact 32-byte salt used to derive the contract ID. |
| [`pub fn constructor(self, args: Value) -> Self`](../../../stellar-colibri/src/contract/deploy.rs#L32) | Supply named constructor fields for spec-based encoding. |
| [`pub fn raw_constructor(self, args: Vec<ScVal>) -> Self`](../../../stellar-colibri/src/contract/deploy.rs#L38) | Supply constructor arguments directly in contract ABI order. |

## Enum ErrorScope

Choose a contract ID explicitly or bind matching to this instance.

`pub enum ErrorScope` · [Source](../../../stellar-colibri/src/contract/load.rs#L31)

| Variant and payload | Behavior |
| --- | --- |
| [`ThisContract`](../../../stellar-colibri/src/contract/load.rs#L33) | Restrict mapping to the current bound address. |
| [`Match(MatchStrategy)`](../../../stellar-colibri/src/contract/load.rs#L35) | Provide an explicit emitter-matching rule. |

**Conversions and other implementations**

- [`impl From<MatchStrategy> for ErrorScope`](../../../stellar-colibri/src/contract/load.rs#L37)

## Struct Invocation

Typed invocation return value accompanied by its confirmed transaction.

`pub struct Invocation<T>` · [Source](../../../stellar-colibri/src/contract/calls.rs#L105)

| Public field | Behavior |
| --- | --- |
| [`submission: Submission`](../../../stellar-colibri/src/contract/calls.rs#L107) | Full receipt with the raw return value and ledger evidence. |
| [`value: Option<T>`](../../../stellar-colibri/src/contract/calls.rs#L109) | Decoded return value, absent if the transaction supplied none. |

## Struct InvocationDecodeError

Decoding failed **after** confirmation. Keep the receipt available for inspection so recovery never needs to repeat a successful transaction.

`pub struct InvocationDecodeError` · [Source](../../../stellar-colibri/src/contract/calls.rs#L115)

| Public field | Behavior |
| --- | --- |
| [`method: String`](../../../stellar-colibri/src/contract/calls.rs#L117) | Method whose confirmed return value failed to decode. |
| [`submission: Submission`](../../../stellar-colibri/src/contract/calls.rs#L119) | Confirmed receipt. Do not resubmit just to retry decoding. |
| [`cause: ColibriError`](../../../stellar-colibri/src/contract/calls.rs#L122) | Original decoder error. |

| Trait implementation | Behavior |
| --- | --- |
| `Display` · [`fn fmt(&self, f: &mut Formatter<'_>) -> Result`](../../../stellar-colibri/src/contract/calls.rs#L113) | Format the value with the standard Rust display formatter. |

**Conversions and other implementations**

- [`impl Error for InvocationDecodeError`](../../../stellar-colibri/src/contract/calls.rs#L113)

## Struct LoadedContractSnapshot

Evidence for one successful network load, including separate ledger reads when applicable.

`pub struct LoadedContractSnapshot` · [Source](../../../stellar-colibri/src/contract/load.rs#L7)

| Public field | Behavior |
| --- | --- |
| [`wasm_hash: Hash`](../../../stellar-colibri/src/contract/load.rs#L9) | Resolved content hash checked against the downloaded bytes. |
| [`observed_at_ledger: u32`](../../../stellar-colibri/src/contract/load.rs#L11) | Ledger at which the contract code was read. |
| [`contract_id: Option<ContractId>`](../../../stellar-colibri/src/contract/load.rs#L13) | Bound contract address, if the load followed a deployed instance. |
| [`executable: ContractExecutable`](../../../stellar-colibri/src/contract/load.rs#L15) | Executable declaration before resolving an external reference. |
| [`instance: Option<Observation>`](../../../stellar-colibri/src/contract/load.rs#L17) | Instance lookup provenance, when applicable. |
| [`reference: Option<Observation>`](../../../stellar-colibri/src/contract/load.rs#L19) | External tag lookup provenance, when applicable. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/contract/load.rs#L5) | Write the value through a Serde serializer. |

## Trait MethodInput

Pair one set of ABI inputs with exactly one return type. Binding generators implement this trait for each non-constructor method.

`pub trait MethodInput` · [Source](../../../stellar-colibri/src/contract/method.rs#L6)

| Associated item | Behavior |
| --- | --- |
| [`type Output: SorobanValue`](../../../stellar-colibri/src/contract/method.rs#L8) | Return type paired with this argument record. |
| [`const NAME: &'static str`](../../../stellar-colibri/src/contract/method.rs#L10) | Original contract function name, independent of Rust naming. |

| Method | Behavior |
| --- | --- |
| [`fn encode(&self) -> Result<Vec<ScVal>>`](../../../stellar-colibri/src/contract/method.rs#L12) | Encode each argument in declaration order. |

## Function read_contract

Encode named arguments, simulate and decode the result using the same specification.

`pub async fn read_contract(pipeline: &ReadFromContractPipeline, contract: &ContractId, spec: &Spec, method: &str, args: &Value) -> Result<Value>` · [Source](../../../stellar-colibri/src/contract/calls.rs#L91)

## Function upload_operation

Build a host-function operation that uploads the given Wasm.

`pub fn upload_operation(bytes: &[u8]) -> Result<Operation>` · [Source](../../../stellar-colibri/src/contract/deploy.rs#L44)
