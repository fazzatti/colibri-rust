# stellar_colibri::processes

[API reference](../README.md) · [Run individual transaction processes](../../guides/processes.md)

Independently callable transaction processes. The pipeline layer composes these same functions, so custom workflows can reuse any subset.

## On this page

**Struct** [`AuthOptions`](#struct-authoptions) · [`ClassicOperationOutcome`](#struct-classicoperationoutcome) · [`ClassicOutcome`](#struct-classicoutcome) · [`ContractErrorFrame`](#struct-contracterrorframe) · [`EnvelopeRequirement`](#struct-enveloperequirement) · [`FailedSimulation`](#struct-failedsimulation) · [`FailedSubmission`](#struct-failedsubmission) · [`FunctionCall`](#struct-functioncall) · [`RestorePreamble`](#struct-restorepreamble) · [`SendOptions`](#struct-sendoptions) · [`Simulation`](#struct-simulation) · [`SimulationDiagnostic`](#struct-simulationdiagnostic) · [`SimulationOptions`](#struct-simulationoptions) · [`SimulationResult`](#struct-simulationresult) · [`SimulationStateChange`](#struct-simulationstatechange) · [`Submission`](#struct-submission) · [`SurfacedError`](#struct-surfacederror) · [`TransactionResponse`](#struct-transactionresponse)

**Enum** [`AuthMode`](#enum-authmode) · [`DiagnosticKind`](#enum-diagnostickind) · [`ErrorSource`](#enum-errorsource) · [`Issuer`](#enum-issuer) · [`LedgerValidity`](#enum-ledgervalidity) · [`SendTransactionStatus`](#enum-sendtransactionstatus) · [`TransactionStatus`](#enum-transactionstatus)

**Function** [`assemble_for_enforcement`](#function-assemble_for_enforcement) · [`contract_error_code`](#function-contract_error_code) · [`enforce_simulation`](#function-enforce_simulation) · [`envelope_signing_requirements`](#function-envelope_signing_requirements) · [`get_contract_id_from_meta`](#function-get_contract_id_from_meta) · [`get_wasm_hash_from_meta`](#function-get_wasm_hash_from_meta) · [`parse_classic_transaction_outcome`](#function-parse_classic_transaction_outcome) · [`parse_failed_simulation`](#function-parse_failed_simulation) · [`parse_simulation`](#function-parse_simulation) · [`reconcile_transaction`](#function-reconcile_transaction) · [`send_transaction`](#function-send_transaction) · [`sign_auth_entries`](#function-sign_auth_entries) · [`sign_envelope`](#function-sign_envelope) · [`simulate_transaction`](#function-simulate_transaction)

## Re-exports

| Also available here | Definition |
| --- | --- |
| `assemble_transaction` | [`stellar_colibri::transaction::assemble_transaction`](transaction.md#function-assemble_transaction) |
| `build_transaction` | [`stellar_colibri::transaction::build_transaction`](transaction.md#function-build_transaction) |
| `wrap_fee_bump` | [`stellar_colibri::transaction::wrap_fee_bump`](transaction.md#function-wrap_fee_bump) |

## Function assemble_for_enforcement

Use the recording data to prepare a delegated operation for enforcement. Ordinary credentials bypass this assembly. Padding is reserved for the final pass.

`pub fn assemble_for_enforcement(base: &TransactionEnvelope, authorized: &Operation, recording: &Assembly) -> Result<TransactionEnvelope>` · [Source](../../../stellar-colibri/src/processes/simulate.rs#L237)

## Enum AuthMode

Authorization behavior requested from the simulation host.

`pub enum AuthMode` · [Source](../../../stellar-colibri/src/processes/simulate.rs#L9)

| Variant and payload | Behavior |
| --- | --- |
| [`Record`](../../../stellar-colibri/src/processes/simulate.rs#L11) | Discover the authorization entries required by the invocation. |
| [`RecordAllowNonroot`](../../../stellar-colibri/src/processes/simulate.rs#L13) | Record authorization including calls outside the root invocation. |
| [`Enforce`](../../../stellar-colibri/src/processes/simulate.rs#L15) | Check supplied credentials during execution. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/processes/simulate.rs#L7) | Write the value through a Serde serializer. |

## Struct AuthOptions

Policy for authorizing a batch of Soroban entries.

`pub struct AuthOptions` · [Source](../../../stellar-colibri/src/processes/authorize.rs#L25)

[Default implementation](../../../stellar-colibri/src/processes/authorize.rs#L24).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`validity: LedgerValidity`](../../../stellar-colibri/src/processes/authorize.rs#L27) | `LedgerValidity::default()` | Ledger validity for newly signed entries. |
| [`remove_unsigned: bool`](../../../stellar-colibri/src/processes/authorize.rs#L30) | `false` | Drop source-only and unsupported unsigned entries. Missing required signers still fail. |

## Struct ClassicOperationOutcome

Successful native operation and its typed result.

`pub struct ClassicOperationOutcome` · [Source](../../../stellar-colibri/src/processes/outcome.rs#L150)

| Public field | Behavior |
| --- | --- |
| [`index: usize`](../../../stellar-colibri/src/processes/outcome.rs#L152) | Zero-based index in the transaction. |
| [`operation: OperationType`](../../../stellar-colibri/src/processes/outcome.rs#L154) | Type of operation that produced the result. |
| [`result: OperationResultTr`](../../../stellar-colibri/src/processes/outcome.rs#L156) | Full XDR result including operation-specific fields. |

## Struct ClassicOutcome

Confirmed native transaction with each successful operation decoded.

`pub struct ClassicOutcome` · [Source](../../../stellar-colibri/src/processes/outcome.rs#L160)

| Public field | Behavior |
| --- | --- |
| [`submission: Submission`](../../../stellar-colibri/src/processes/outcome.rs#L162) | Receipt, including the outer envelope for a fee bump. |
| [`fee_charged: i64`](../../../stellar-colibri/src/processes/outcome.rs#L164) | Actual total fee charged to the payer in stroops. |
| [`operations: Vec<ClassicOperationOutcome>`](../../../stellar-colibri/src/processes/outcome.rs#L166) | Successful results in original operation order. |

## Function contract_error_code

Extract the first well-formed decimal contract error code in a host message.

`pub fn contract_error_code(text: &str) -> Option<u32>` · [Source](../../../stellar-colibri/src/processes/diagnostics.rs#L205)

## Struct ContractErrorFrame

One contract error associated with a specific emitting invocation.

`pub struct ContractErrorFrame` · [Source](../../../stellar-colibri/src/processes/diagnostics.rs#L53)

| Public field | Behavior |
| --- | --- |
| [`code: u32`](../../../stellar-colibri/src/processes/diagnostics.rs#L55) | Contract-local error number. |
| [`contract_id: ContractId`](../../../stellar-colibri/src/processes/diagnostics.rs#L57) | ID of the contract reporting this error. |
| [`event_index: usize`](../../../stellar-colibri/src/processes/diagnostics.rs#L59) | Index in the original diagnostic event sequence. |
| [`successful: bool`](../../../stellar-colibri/src/processes/diagnostics.rs#L61) | Whether the containing call was marked successful. |
| [`issued_from: Issuer`](../../../stellar-colibri/src/processes/diagnostics.rs#L63) | Whether the emitter matches the root contract. |
| [`data: Parsed`](../../../stellar-colibri/src/processes/diagnostics.rs#L65) | Decoded data carried by this diagnostic. |

## Enum DiagnosticKind

Structured interpretation of a decoded host diagnostic.

`pub enum DiagnosticKind` · [Source](../../../stellar-colibri/src/processes/diagnostics.rs#L27)

| Variant and payload | Behavior |
| --- | --- |
| [`FunctionCall(FunctionCall)`](../../../stellar-colibri/src/processes/diagnostics.rs#L29) | A call boundary identifying the callee. |
| [`ContractError(u32)`](../../../stellar-colibri/src/processes/diagnostics.rs#L31) | A contract-specific error number. |
| [`Diagnostic`](../../../stellar-colibri/src/processes/diagnostics.rs#L33) | A diagnostic that remains available through its topics and data. |

## Function enforce_simulation

Re-simulate an envelope with delegated authorization. Reuse the recording for ordinary entries.

`pub async fn enforce_simulation(tx: &TransactionEnvelope, recording: Simulation, rpc: &RpcClient) -> Result<Simulation>` · [Source](../../../stellar-colibri/src/processes/simulate.rs#L255)

## Function envelope_signing_requirements

First occurrence determines order. Repeated accounts use the highest threshold. Fee bumps require only a low-threshold authorization from the outer payer.

`pub fn envelope_signing_requirements(tx: &TransactionEnvelope) -> Vec<EnvelopeRequirement>` · [Source](../../../stellar-colibri/src/processes/envelope.rs#L14)

## Struct EnvelopeRequirement

Account and threshold needed to sign one transaction envelope.

`pub struct EnvelopeRequirement` · [Source](../../../stellar-colibri/src/processes/envelope.rs#L6)

| Public field | Behavior |
| --- | --- |
| [`address: AccountId`](../../../stellar-colibri/src/processes/envelope.rs#L8) | Base account ID after resolving any muxed source. |
| [`threshold: OperationThreshold`](../../../stellar-colibri/src/processes/envelope.rs#L10) | Highest required authorization category for this account. |

## Enum ErrorSource

Source used to determine the surfaced contract error number.

`pub enum ErrorSource` · [Source](../../../stellar-colibri/src/processes/diagnostics.rs#L70)

| Variant and payload | Behavior |
| --- | --- |
| [`DiagnosticEvent`](../../../stellar-colibri/src/processes/diagnostics.rs#L72) | The last contract error frame supplied the code. |
| [`SimulationErrorString`](../../../stellar-colibri/src/processes/diagnostics.rs#L74) | The simulation error text supplied the code. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/processes/diagnostics.rs#L68) | Write the value through a Serde serializer. |

## Struct FailedSimulation

Structured failure with the original RPC response and a best-effort diagnostic stack.

`pub struct FailedSimulation` · [Source](../../../stellar-colibri/src/processes/diagnostics.rs#L88)

| Public field | Behavior |
| --- | --- |
| [`root_invocation: Option<FunctionCall>`](../../../stellar-colibri/src/processes/diagnostics.rs#L90) | Root call when the diagnostics identify it. |
| [`contract_error: Option<SurfacedError>`](../../../stellar-colibri/src/processes/diagnostics.rs#L92) | Contract error selected from the response text or stack. |
| [`diagnostic_events: Vec<SimulationDiagnostic>`](../../../stellar-colibri/src/processes/diagnostics.rs#L94) | Successfully decoded diagnostic events. |
| [`contract_error_stack: Vec<ContractErrorFrame>`](../../../stellar-colibri/src/processes/diagnostics.rs#L96) | Contract error frames in event order. |
| [`message: String`](../../../stellar-colibri/src/processes/diagnostics.rs#L98) | Original server error message. |
| [`response: Value`](../../../stellar-colibri/src/processes/diagnostics.rs#L100) | Original simulation response, including fields unknown to this SDK. |

| Method | Behavior |
| --- | --- |
| [`pub fn from_events(message: &str, events: &[DiagnosticEvent]) -> Self`](../../../stellar-colibri/src/processes/diagnostics.rs#L272) | Interpret already decoded diagnostics with a supplied failure message. |
| [`pub fn from_error(error: &ColibriError) -> Option<&Self>`](../../../stellar-colibri/src/processes/diagnostics.rs#L284) | Borrow this typed failure when it is the immediate cause of a Colibri error. |
| [`pub fn into_error(self) -> ColibriError`](../../../stellar-colibri/src/processes/diagnostics.rs#L289) | Attach portable diagnostics and retain the full failure as the native cause. |
| [`pub fn existing_asset_contract(&self) -> Result<ContractId>`](../../../stellar-colibri/src/processes/diagnostics.rs#L308) | Recover the existing SAC ID from the host's already-deployed diagnostic. |

| Trait implementation | Behavior |
| --- | --- |
| `Display` · [`fn fmt(&self, f: &mut Formatter<'_>) -> Result`](../../../stellar-colibri/src/processes/diagnostics.rs#L103) | Format the value with the standard Rust display formatter. |

**Conversions and other implementations**

- [`impl Error for FailedSimulation`](../../../stellar-colibri/src/processes/diagnostics.rs#L107)

## Struct FailedSubmission

Both rejected submissions and failed transactions retain their full RPC evidence. Corrupt optional diagnostics never hide the original failure.

`pub struct FailedSubmission` · [Source](../../../stellar-colibri/src/processes/send.rs#L61)

| Public field | Behavior |
| --- | --- |
| [`envelope: TransactionEnvelope`](../../../stellar-colibri/src/processes/send.rs#L63) | Submitted bytes are available through the native error, separate from serialized diagnostics. |
| [`hash: String`](../../../stellar-colibri/src/processes/send.rs#L65) | Locally computed transaction hash for reconciliation. |
| [`failure: TransactionFailure`](../../../stellar-colibri/src/processes/send.rs#L67) | Decoded transaction, operation, resource and fee failures when available. |
| [`response: Value`](../../../stellar-colibri/src/processes/send.rs#L69) | Complete server response. |
| [`diagnostic_events: Vec<DiagnosticEvent>`](../../../stellar-colibri/src/processes/send.rs#L71) | Decodable diagnostic events supplied with the failure. |
| [`result: Option<TransactionResult>`](../../../stellar-colibri/src/processes/send.rs#L73) | Decoded transaction result if present and valid. |
| [`result_meta: Option<TransactionMeta>`](../../../stellar-colibri/src/processes/send.rs#L75) | Decoded transaction metadata if present and valid. |

| Method | Behavior |
| --- | --- |
| [`pub fn from_error(error: &ColibriError) -> Option<&Self>`](../../../stellar-colibri/src/processes/send.rs#L79) | Borrow a rejected or failed submission carried as a native error cause. |

| Trait implementation | Behavior |
| --- | --- |
| `Display` · [`fn fmt(&self, f: &mut Formatter<'_>) -> Result`](../../../stellar-colibri/src/processes/send.rs#L59) | Format the value with the standard Rust display formatter. |

**Conversions and other implementations**

- [`impl Error for FailedSubmission`](../../../stellar-colibri/src/processes/send.rs#L59)

## Struct FunctionCall

Observed contract call identified by its contract and function name.

`pub struct FunctionCall` · [Source](../../../stellar-colibri/src/processes/diagnostics.rs#L19)

| Public field | Behavior |
| --- | --- |
| [`contract_id: ContractId`](../../../stellar-colibri/src/processes/diagnostics.rs#L21) | Called contract. |
| [`function_name: String`](../../../stellar-colibri/src/processes/diagnostics.rs#L23) | Function symbol supplied in the diagnostic. |

## Function get_contract_id_from_meta

Extract the new contract address from deployment transaction metadata.

`pub fn get_contract_id_from_meta(input: XdrInput<'_, TransactionMeta>) -> Result<ContractId>` · [Source](../../../stellar-colibri/src/processes/outcome.rs#L111)

## Function get_wasm_hash_from_meta

Extract the hexadecimal Wasm hash from upload transaction metadata.

`pub fn get_wasm_hash_from_meta(input: XdrInput<'_, TransactionMeta>) -> Result<String>` · [Source](../../../stellar-colibri/src/processes/outcome.rs#L104)

## Enum Issuer

Apparent origin of a diagnostic relative to the root contract.

`pub enum Issuer` · [Source](../../../stellar-colibri/src/processes/diagnostics.rs#L11)

| Variant and payload | Behavior |
| --- | --- |
| [`RootInvocation`](../../../stellar-colibri/src/processes/diagnostics.rs#L13) | The emitting contract ID equals the root contract ID. |
| [`SubInvocation`](../../../stellar-colibri/src/processes/diagnostics.rs#L15) | The diagnostic came from another contract in the call tree. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/processes/diagnostics.rs#L9) | Write the value through a Serde serializer. |

## Enum LedgerValidity

How to choose the last ledger in which an authorization is valid.

`pub enum LedgerValidity` · [Source](../../../stellar-colibri/src/kernel.rs#L132)

[Default implementation](../../../stellar-colibri/src/kernel.rs#L140) selects `LedgerValidity::Ledgers(120)`.

| Variant and payload | Behavior |
| --- | --- |
| [`Until(u32)`](../../../stellar-colibri/src/kernel.rs#L134) | Absolute expiration. No network lookup is necessary. |
| [`Ledgers(u32)`](../../../stellar-colibri/src/kernel.rs#L136) | Ledger distance from the latest published ledger. |
| [`Seconds(u32)`](../../../stellar-colibri/src/kernel.rs#L138) | Round up to whole five-second ledger intervals. |

| Method | Behavior |
| --- | --- |
| [`pub async fn resolve(self, rpc: &RpcClient) -> Result<u32>`](../../../stellar-colibri/src/processes/authorize.rs#L7) | Resolve an absolute sequence or add a checked distance to RPC’s latest ledger. |

## Function parse_classic_transaction_outcome

Decode classic results through either an ordinary or fee-bump envelope.

`pub fn parse_classic_transaction_outcome(submission: Submission) -> Result<ClassicOutcome>` · [Source](../../../stellar-colibri/src/processes/outcome.rs#L196)

## Function parse_failed_simulation

A malformed diagnostic does not hide later events. Indices refer to the original response, including any skipped events.

`pub fn parse_failed_simulation(response: Value) -> FailedSimulation` · [Source](../../../stellar-colibri/src/processes/diagnostics.rs#L256)

## Function parse_simulation

Decode a recorded simulation or return the structured failure with the original RPC response retained. No restoration is submitted implicitly.

`pub fn parse_simulation(raw: Value) -> Result<Simulation>` · [Source](../../../stellar-colibri/src/processes/simulate.rs#L197)

## Function reconcile_transaction

Reconcile an uncertain submission by its locally computed hash. The original signed envelope is never submitted again.

`pub async fn reconcile_transaction(tx: &TransactionEnvelope, rpc: &RpcClient, passphrase: &str, options: SendOptions) -> Result<Submission>` · [Source](../../../stellar-colibri/src/processes/send.rs#L202)

## Struct RestorePreamble

Restore information returned for archived ledger entries.

`pub struct RestorePreamble` · [Source](../../../stellar-colibri/src/processes/simulate.rs#L58)

| Public field | Behavior |
| --- | --- |
| [`min_resource_fee: u64`](../../../stellar-colibri/src/processes/simulate.rs#L60) | Minimum resource charge in stroops for the restoration. |
| [`transaction_data: SorobanTransactionData`](../../../stellar-colibri/src/processes/simulate.rs#L62) | Footprint and resources for restoring the archived entries. |

## Function send_transaction

Submit once, then poll PENDING until completion. A timeout or transport error carries the local transaction hash for later reconciliation.

`pub async fn send_transaction(tx: &TransactionEnvelope, rpc: &RpcClient, passphrase: &str, options: SendOptions) -> Result<Submission>` · [Source](../../../stellar-colibri/src/processes/send.rs#L214)

## Struct SendOptions

Confirmation deadline and delay between RPC polls.

`pub struct SendOptions` · [Source](../../../stellar-colibri/src/processes/send.rs#L9)

[Default implementation](../../../stellar-colibri/src/processes/send.rs#L17).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`timeout: Duration`](../../../stellar-colibri/src/processes/send.rs#L11) | `Duration::from_secs(45)` | Fallback timeout, 45 seconds by default. |
| [`wait_interval: Duration`](../../../stellar-colibri/src/processes/send.rs#L13) | `Duration::from_millis(500)` | Delay between lookups, 500 milliseconds by default. |
| [`use_transaction_timeout: bool`](../../../stellar-colibri/src/processes/send.rs#L15) | `true` | Use the transaction’s remaining time window when available. Enabled by default. |

| Method | Behavior |
| --- | --- |
| [`pub fn validate(&self) -> Result<()>`](../../../stellar-colibri/src/processes/send.rs#L29) | Require a timeout of at least one second and a polling delay of at least 100 milliseconds. |

## Enum SendTransactionStatus

The initial RPC acknowledgement. Only PENDING begins confirmation polling.

`pub enum SendTransactionStatus` · [Source](../../../stellar-colibri/src/processes/send.rs#L169)

| Variant and payload | Behavior |
| --- | --- |
| [`Pending`](../../../stellar-colibri/src/processes/send.rs#L171) | Accepted for processing. Poll by hash to find the eventual result. |
| [`Duplicate`](../../../stellar-colibri/src/processes/send.rs#L173) | The node already knows the transaction. |
| [`TryAgainLater`](../../../stellar-colibri/src/processes/send.rs#L175) | The node declined it temporarily. The SDK leaves retry decisions to the caller. |
| [`Error`](../../../stellar-colibri/src/processes/send.rs#L177) | The node rejected the transaction and may supply a result XDR. |

| Method | Behavior |
| --- | --- |
| [`pub fn from_response(response: &Value) -> Option<Self>`](../../../stellar-colibri/src/processes/send.rs#L181) | Return None for missing, malformed or unrecognized status values. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/processes/send.rs#L167) | Write the value through a Serde serializer. |

## Function sign_auth_entries

Source credentials come first, then previously signed entries and finally entries signed during this pass. Partially signed delegate trees are retained.

`pub async fn sign_auth_entries(entries: &[SorobanAuthorizationEntry], rpc: &RpcClient, signers: &Signers, passphrase: &str, options: AuthOptions) -> Result<Vec<SorobanAuthorizationEntry>>` · [Source](../../../stellar-colibri/src/processes/authorize.rs#L83)

## Function sign_envelope

Preflight every required target and extra signer before contacting a signer. Sign once per key, preserving the exact pre-existing envelope.

`pub async fn sign_envelope(tx: &TransactionEnvelope, requirements: &[EnvelopeRequirement], signers: &Signers, passphrase: &str) -> Result<TransactionEnvelope>` · [Source](../../../stellar-colibri/src/processes/envelope.rs#L193)

## Function simulate_transaction

Simulate with upgraded authorization enabled and the server’s default mode.

`pub async fn simulate_transaction(tx: &TransactionEnvelope, rpc: &RpcClient) -> Result<Simulation>` · [Source](../../../stellar-colibri/src/processes/simulate.rs#L232)

## Struct Simulation

Successful simulation containing predicted resources, return data and protocol evidence.

`pub struct Simulation` · [Source](../../../stellar-colibri/src/processes/simulate.rs#L67)

| Public field | Behavior |
| --- | --- |
| [`latest_ledger: u32`](../../../stellar-colibri/src/processes/simulate.rs#L69) | Latest ledger observed by the simulator. |
| [`transaction_data: SorobanTransactionData`](../../../stellar-colibri/src/processes/simulate.rs#L71) | Soroban footprint and budget for assembly. |
| [`min_resource_fee: u64`](../../../stellar-colibri/src/processes/simulate.rs#L73) | Minimum resource fee quoted by RPC, in stroops. |
| [`events: Vec<DiagnosticEvent>`](../../../stellar-colibri/src/processes/simulate.rs#L75) | Decoded host diagnostics. |
| [`result: Option<SimulationResult>`](../../../stellar-colibri/src/processes/simulate.rs#L77) | Invocation result when the operation returns one. |
| [`restore_preamble: Option<RestorePreamble>`](../../../stellar-colibri/src/processes/simulate.rs#L79) | Restoration data, if required before the invocation can proceed. |
| [`state_changes: Vec<SimulationStateChange>`](../../../stellar-colibri/src/processes/simulate.rs#L81) | Predicted ledger modifications in server order. |
| [`raw: Value`](../../../stellar-colibri/src/processes/simulate.rs#L83) | Original simulation result for replay and inspection. |

| Method | Behavior |
| --- | --- |
| [`pub fn needs_restore(&self) -> bool`](../../../stellar-colibri/src/processes/simulate.rs#L87) | Whether RPC supplied a restoration preamble. |
| [`pub fn return_value(&self) -> Option<&ScVal>`](../../../stellar-colibri/src/processes/simulate.rs#L91) | Borrow the simulated result without taking ownership of the other evidence. |
| [`pub fn auth(&self) -> &[SorobanAuthorizationEntry]`](../../../stellar-colibri/src/processes/simulate.rs#L95) | Borrow the recorded authorizations, empty if there was no invocation result. |

## Struct SimulationDiagnostic

One diagnostic event in its original simulation order.

`pub struct SimulationDiagnostic` · [Source](../../../stellar-colibri/src/processes/diagnostics.rs#L37)

| Public field | Behavior |
| --- | --- |
| [`index: usize`](../../../stellar-colibri/src/processes/diagnostics.rs#L39) | Zero-based position including any malformed events skipped during decoding. |
| [`successful: bool`](../../../stellar-colibri/src/processes/diagnostics.rs#L41) | Whether the host marked this event as part of a successful call. |
| [`contract_id: Option<ContractId>`](../../../stellar-colibri/src/processes/diagnostics.rs#L43) | Emitting contract if the host identified one. |
| [`topics: Vec<Parsed>`](../../../stellar-colibri/src/processes/diagnostics.rs#L45) | Decoded diagnostic topics in protocol order. |
| [`data: Parsed`](../../../stellar-colibri/src/processes/diagnostics.rs#L47) | Decoded event payload. |
| [`kind: DiagnosticKind`](../../../stellar-colibri/src/processes/diagnostics.rs#L49) | Recognized call or error, or a generic diagnostic. |

## Struct SimulationOptions

Controls sent with the RPC simulation request.

`pub struct SimulationOptions` · [Source](../../../stellar-colibri/src/processes/simulate.rs#L19)

[Default implementation](../../../stellar-colibri/src/processes/simulate.rs#L27).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`auth_mode: Option<AuthMode>`](../../../stellar-colibri/src/processes/simulate.rs#L21) | `None` | Explicit mode or `None` to let RPC select it from the envelope. |
| [`instruction_leeway: Option<u32>`](../../../stellar-colibri/src/processes/simulate.rs#L23) | `None` | Requested extra instruction allowance. |
| [`use_upgraded_auth: bool`](../../../stellar-colibri/src/processes/simulate.rs#L25) | `true` | Ask for upgraded authorization formats. Enabled by default. |

## Struct SimulationResult

Host function result from a simulation.

`pub struct SimulationResult` · [Source](../../../stellar-colibri/src/processes/simulate.rs#L38)

| Public field | Behavior |
| --- | --- |
| [`auth: Vec<SorobanAuthorizationEntry>`](../../../stellar-colibri/src/processes/simulate.rs#L40) | Authorization entries returned by the simulation. |
| [`retval: ScVal`](../../../stellar-colibri/src/processes/simulate.rs#L42) | Returned Soroban value, including explicit void. |

## Struct SimulationStateChange

Predicted ledger change from a simulation.

`pub struct SimulationStateChange` · [Source](../../../stellar-colibri/src/processes/simulate.rs#L46)

| Public field | Behavior |
| --- | --- |
| [`kind: String`](../../../stellar-colibri/src/processes/simulate.rs#L48) | Server’s change kind. |
| [`key: LedgerKey`](../../../stellar-colibri/src/processes/simulate.rs#L50) | Affected ledger key. |
| [`before: Option<LedgerEntry>`](../../../stellar-colibri/src/processes/simulate.rs#L52) | Entry before execution, absent for a creation. |
| [`after: Option<LedgerEntry>`](../../../stellar-colibri/src/processes/simulate.rs#L54) | Predicted entry after execution, absent for a deletion. |

## Struct Submission

Confirmed successful transaction together with the evidence returned by RPC.

`pub struct Submission` · [Source](../../../stellar-colibri/src/processes/outcome.rs#L29)

| Public field | Behavior |
| --- | --- |
| [`hash: String`](../../../stellar-colibri/src/processes/outcome.rs#L31) | Hexadecimal transaction hash. |
| [`ledger: u32`](../../../stellar-colibri/src/processes/outcome.rs#L33) | Ledger in which the envelope was included. |
| [`created_at: u64`](../../../stellar-colibri/src/processes/outcome.rs#L35) | Reported creation time in Unix seconds. |
| [`return_value: Option<ScVal>`](../../../stellar-colibri/src/processes/outcome.rs#L37) | Soroban return value if present in the confirmed metadata. |
| [`response: TransactionResponse`](../../../stellar-colibri/src/processes/outcome.rs#L39) | Original and decoded RPC result. |

| Method | Behavior |
| --- | --- |
| [`pub fn decode_with<T>(self, method: &str, decode: impl FnOnce(&ScVal) -> Result<T>) -> Result<Invocation<T>>`](../../../stellar-colibri/src/contract/calls.rs#L126) | Decode an optional return value locally, retaining the receipt even on failure. |
| [`pub fn decode_as<T: SorobanValue>(self, method: &str) -> Result<Invocation<T>>`](../../../stellar-colibri/src/contract/calls.rs#L147) | Decode a confirmed return value using the requested Soroban type. |
| [`pub fn from_rpc(hash: &str, raw: Value) -> Result<Self>`](../../../stellar-colibri/src/processes/outcome.rs#L119) | Decode a successful getTransaction result, retaining the raw JSON for replay. |
| [`pub fn wasm_hash(&self) -> Result<String>`](../../../stellar-colibri/src/processes/outcome.rs#L136) | Read the returned code hash after a Wasm upload. |
| [`pub fn contract_id(&self) -> Result<ContractId>`](../../../stellar-colibri/src/processes/outcome.rs#L140) | Read the returned contract ID after a deployment. |
| [`pub fn classic_outcome(self) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/processes/outcome.rs#L144) | Check each classic operation and keep the original receipt on success. |

## Struct SurfacedError

Error exposed to callers and its matching diagnostic positions.

`pub struct SurfacedError` · [Source](../../../stellar-colibri/src/processes/diagnostics.rs#L78)

| Public field | Behavior |
| --- | --- |
| [`code: u32`](../../../stellar-colibri/src/processes/diagnostics.rs#L80) | Selected contract error number. |
| [`source: ErrorSource`](../../../stellar-colibri/src/processes/diagnostics.rs#L82) | Evidence used to select this number. |
| [`matching_event_indexes: Vec<usize>`](../../../stellar-colibri/src/processes/diagnostics.rs#L84) | All matching indices, allowing repeated codes in nested calls. |

## Struct TransactionResponse

Successful RPC response with protocol values decoded and the raw result retained.

`pub struct TransactionResponse` · [Source](../../../stellar-colibri/src/processes/outcome.rs#L10)

| Public field | Behavior |
| --- | --- |
| [`envelope_xdr: TransactionEnvelope`](../../../stellar-colibri/src/processes/outcome.rs#L12) | Confirmed envelope, including signatures. |
| [`result_xdr: TransactionResult`](../../../stellar-colibri/src/processes/outcome.rs#L14) | Outer transaction result, including the actual fee. |
| [`result_meta_xdr: TransactionMeta`](../../../stellar-colibri/src/processes/outcome.rs#L16) | Ledger metadata with state changes and any Soroban return value. |
| [`diagnostic_events: Vec<DiagnosticEvent>`](../../../stellar-colibri/src/processes/outcome.rs#L18) | Host diagnostics supplied with the response. |
| [`contract_events: Vec<Vec<ContractEvent>>`](../../../stellar-colibri/src/processes/outcome.rs#L20) | Contract events grouped by operation. |
| [`transaction_events: Vec<TransactionEvent>`](../../../stellar-colibri/src/processes/outcome.rs#L22) | Transaction-level events outside individual operations. |
| [`raw: Value`](../../../stellar-colibri/src/processes/outcome.rs#L24) | Server response before typed decoding. |

## Enum TransactionStatus

Outcome of a transaction lookup by hash.

`pub enum TransactionStatus` · [Source](../../../stellar-colibri/src/processes/send.rs#L49)

| Variant and payload | Behavior |
| --- | --- |
| [`NotFound(Value)`](../../../stellar-colibri/src/processes/send.rs#L51) | RPC has no result yet. The raw reply is available for diagnosis. |
| [`Success(Box<Submission>)`](../../../stellar-colibri/src/processes/send.rs#L53) | Confirmed transaction with a successfully decoded receipt. |
| [`Failed(Value)`](../../../stellar-colibri/src/processes/send.rs#L55) | Failed transaction with its original failure response. |
