# stellar_colibri::transaction

[API reference](../README.md) · [Build a payment and follow its receipt](../../guides/payments.md)

Transaction construction, resource assembly and fee policies. `sequence` is the source account's current sequence, before incrementing. An explicit sequence enables fully offline construction.

## On this page

**Struct** [`Assembly`](#struct-assembly) · [`FailedResources`](#struct-failedresources) · [`FailedResourceUsage`](#struct-failedresourceusage) · [`OperationFailure`](#struct-operationfailure) · [`TransactionBuilder`](#struct-transactionbuilder) · [`TransactionFailure`](#struct-transactionfailure) · [`TransactionFailureFees`](#struct-transactionfailurefees) · [`TransactionPreconditions`](#struct-transactionpreconditions)

**Enum** [`FeeStage`](#enum-feestage) · [`TransactionFee`](#enum-transactionfee)

**Function** [`assemble_transaction`](#function-assemble_transaction) · [`build_transaction`](#function-build_transaction) · [`inclusion_fee`](#function-inclusion_fee) · [`inner`](#function-inner) · [`is_fee_bump`](#function-is_fee_bump) · [`is_smart_contract`](#function-is_smart_contract) · [`is_transaction`](#function-is_transaction) · [`operation_types`](#function-operation_types) · [`operations`](#function-operations) · [`parse_error_result`](#function-parse_error_result) · [`parse_error_result_json`](#function-parse_error_result_json) · [`parse_transaction_failure`](#function-parse_transaction_failure) · [`resource_fee`](#function-resource_fee) · [`source`](#function-source) · [`text_memo`](#function-text_memo) · [`time_bounds`](#function-time_bounds) · [`timeout_millis`](#function-timeout_millis) · [`timeout_seconds`](#function-timeout_seconds) · [`total_fee`](#function-total_fee) · [`unix_seconds`](#function-unix_seconds) · [`with_fee`](#function-with_fee) · [`wrap_fee_bump`](#function-wrap_fee_bump) · [`wrap_fee_bump_decimal`](#function-wrap_fee_bump_decimal)

**Constant** [`MAXIMUM_TRANSACTION_FEE`](#constant-maximum_transaction_fee) · [`MINIMUM_BASE_FEE`](#constant-minimum_base_fee) · [`NO_LIMIT`](#constant-no_limit) · [`SMART_CONTRACT_OPERATIONS`](#constant-smart_contract_operations)

**Import** [`LedgerBounds`](#import-ledgerbounds) · [`Memo`](#import-memo) · [`Operation`](#import-operation) · [`OperationBody`](#import-operationbody) · [`Preconditions`](#import-preconditions) · [`TimeBounds`](#import-timebounds) · [`TransactionEnvelope`](#import-transactionenvelope)

## Function assemble_transaction

Apply the new authorization, resources and fee to a single host-function invocation and clear previous signatures.

`pub fn assemble_transaction(base: &TransactionEnvelope, settings: &Assembly) -> Result<TransactionEnvelope>` · [Source](../../../stellar-colibri/src/transaction/assemble.rs#L85)

## Struct Assembly

Inputs for the final Soroban assembly. Start from the original transaction, preserving sources, memo and preconditions. Changed payloads require signing again.

`pub struct Assembly` · [Source](../../../stellar-colibri/src/transaction/assemble.rs#L6)

[Default implementation](../../../stellar-colibri/src/transaction/assemble.rs#L5).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`data: Option<SorobanTransactionData>`](../../../stellar-colibri/src/transaction/assemble.rs#L8) | `None` | Simulated footprint and resource declaration. |
| [`auth: VecM<SorobanAuthorizationEntry>`](../../../stellar-colibri/src/transaction/assemble.rs#L10) | `VecM::default()` | Authorization entries to install on the invocation in order. |
| [`transaction_fee: Option<TransactionFee>`](../../../stellar-colibri/src/transaction/assemble.rs#L12) | `None` | Optional replacement bid. Omit to retain the original inclusion component. |
| [`resource_fee: Option<u64>`](../../../stellar-colibri/src/transaction/assemble.rs#L14) | `None` | Absolute resource fee in stroops. Mutually exclusive with `resources`. |
| [`resources: Option<TransactionResources>`](../../../stellar-colibri/src/transaction/assemble.rs#L16) | `None` | Per-field budget changes applied to `data` before computing the total fee. |

| Method | Behavior |
| --- | --- |
| [`pub fn with_auth(self, entries: Vec<SorobanAuthorizationEntry>) -> Result<Self>`](../../../stellar-colibri/src/transaction/assemble.rs#L20) | Replace all authorization entries and enforce the XDR vector bound. |
| [`pub fn with_xdr(self, data: &str) -> Result<Self>`](../../../stellar-colibri/src/transaction/assemble.rs#L27) | Decode simulated Soroban transaction data from base64 XDR. |
| [`pub fn with_resource_fee(self, amount: &str) -> Result<Self>`](../../../stellar-colibri/src/transaction/assemble.rs#L32) | Set a decimal integer resource fee in stroops. |
| [`pub fn assemble(&self, base: &TransactionEnvelope) -> Result<TransactionEnvelope>`](../../../stellar-colibri/src/transaction/assemble.rs#L68) | Assemble an unsigned transaction, leaving the input untouched. |

## Function build_transaction

Validate fees and operations, optionally fetch the source sequence and build the envelope.

`pub async fn build_transaction(input: &TransactionBuilder, rpc: Option<&RpcClient>) -> Result<TransactionEnvelope>` · [Source](../../../stellar-colibri/src/transaction/build.rs#L287)

## Struct FailedResources

Budgets and measured use for the failed contract transaction.

`pub struct FailedResources` · [Source](../../../stellar-colibri/src/transaction/failure.rs#L51)

| Public field | Behavior |
| --- | --- |
| [`instructions: FailedResourceUsage`](../../../stellar-colibri/src/transaction/failure.rs#L53) | CPU instruction counts. |
| [`disk_read_bytes: FailedResourceUsage`](../../../stellar-colibri/src/transaction/failure.rs#L55) | Disk reads in bytes. |
| [`write_bytes: FailedResourceUsage`](../../../stellar-colibri/src/transaction/failure.rs#L57) | Writes in bytes. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/transaction/failure.rs#L49) | Write the value through a Serde serializer. |

## Struct FailedResourceUsage

Resource budget and any counters actually present in diagnostics.

`pub struct FailedResourceUsage` · [Source](../../../stellar-colibri/src/transaction/failure.rs#L20)

| Public field | Behavior |
| --- | --- |
| [`declared: u32`](../../../stellar-colibri/src/transaction/failure.rs#L22) | Quantity declared in the transaction. |
| [`used: Option<String>`](../../../stellar-colibri/src/transaction/failure.rs#L25) | Observed count in decimal, when present. |
| [`exceeded_by: Option<String>`](../../../stellar-colibri/src/transaction/failure.rs#L28) | Positive excess above the declared amount, when observed. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/transaction/failure.rs#L18) | Write the value through a Serde serializer. |

## Enum FeeStage

Context that determines whether fee validation returns builder or assembly errors.

`pub enum FeeStage` · [Source](../../../stellar-colibri/src/transaction/fee.rs#L10)

| Variant and payload | Behavior |
| --- | --- |
| [`Build`](../../../stellar-colibri/src/transaction/fee.rs#L12) | Initial transaction construction. |
| [`Assemble`](../../../stellar-colibri/src/transaction/fee.rs#L14) | Final Soroban transaction assembly. |

## Function inclusion_fee

Subtract the resource component from the total bid using widened arithmetic.

`pub fn inclusion_fee(tx: &TransactionEnvelope) -> i128` · [Source](../../../stellar-colibri/src/transaction/mod.rs#L124)

## Function inner

Borrow the signed V1 envelope wrapped by a fee bump.

`pub fn inner(bump: &FeeBumpTransactionEnvelope) -> &TransactionV1Envelope` · [Source](../../../stellar-colibri/src/transaction/mod.rs#L38)

## Function is_fee_bump

Whether the envelope has an outer fee payer.

`pub fn is_fee_bump(tx: &TransactionEnvelope) -> bool` · [Source](../../../stellar-colibri/src/transaction/mod.rs#L30)

## Function is_smart_contract

Identify a single Soroban operation, optionally inside a fee bump.

`pub fn is_smart_contract(tx: &TransactionEnvelope, include_inner: bool) -> bool` · [Source](../../../stellar-colibri/src/transaction/mod.rs#L65)

## Function is_transaction

Whether the envelope is an ordinary V0 or V1 transaction.

`pub fn is_transaction(tx: &TransactionEnvelope) -> bool` · [Source](../../../stellar-colibri/src/transaction/mod.rs#L34)

## Import LedgerBounds

Ledger sequence interval constraining transaction validity. Imported from `crate::xdr::LedgerBounds`. [Import](../../../stellar-colibri/src/transaction/mod.rs#L15)

## Constant MAXIMUM_TRANSACTION_FEE

Maximum ordinary transaction fee representable in XDR.

`pub const MAXIMUM_TRANSACTION_FEE: u32 = u32::MAX; // 4_294_967_295u32` · [Source](../../../stellar-colibri/src/transaction/fee.rs#L6)

## Import Memo

Transaction-level memo union. Select one supported arm before signing. Imported from `crate::xdr::Memo`. [Import](../../../stellar-colibri/src/transaction/mod.rs#L15)

## Constant MINIMUM_BASE_FEE

Minimum base bid in stroops per operation accepted by the builder.

`pub const MINIMUM_BASE_FEE: u64 = 100;` · [Source](../../../stellar-colibri/src/transaction/fee.rs#L4)

## Constant NO_LIMIT

Sentinel for the absence of an upper time bound in Stellar XDR.

`pub const NO_LIMIT: u64 = 0;` · [Source](../../../stellar-colibri/src/transaction/build.rs#L4)

## Import Operation

One operation body with an optional source account. Imported from `crate::xdr::Operation`. [Import](../../../stellar-colibri/src/transaction/mod.rs#L15)

## Function operation_types

Collect operation discriminants in their original order.

`pub fn operation_types(tx: &TransactionEnvelope) -> Vec<OperationType>` · [Source](../../../stellar-colibri/src/transaction/mod.rs#L51)

## Import OperationBody

Protocol union that determines the operation and its payload. Imported from `crate::xdr::OperationBody`. [Import](../../../stellar-colibri/src/transaction/mod.rs#L15)

## Struct OperationFailure

Operation-level evidence extracted from a failed transaction.

`pub struct OperationFailure` · [Source](../../../stellar-colibri/src/transaction/failure.rs#L7)

| Public field | Behavior |
| --- | --- |
| [`index: usize`](../../../stellar-colibri/src/transaction/failure.rs#L9) | Zero-based position in the operation list. |
| [`operation: Option<String>`](../../../stellar-colibri/src/transaction/failure.rs#L12) | Operation type if its inner result was available. |
| [`code: String`](../../../stellar-colibri/src/transaction/failure.rs#L14) | Stable operation result name. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/transaction/failure.rs#L6) | Write the value through a Serde serializer. |

## Function operations

Borrow the executable operations, looking through a fee bump when necessary.

`pub fn operations(tx: &TransactionEnvelope) -> &[Operation]` · [Source](../../../stellar-colibri/src/transaction/mod.rs#L43)

## Function parse_error_result

Return the outer transaction result name in the portable error-list shape.

`pub fn parse_error_result(result: Option<&TransactionResult>) -> Option<Vec<String>>` · [Source](../../../stellar-colibri/src/transaction/failure.rs#L233)

## Function parse_error_result_json

Parse decoded RPC results from a third-party XDR adapter. Native envelopes should use `parse_error_result` to avoid the intermediate JSON.

`pub fn parse_error_result_json(raw: &Value) -> Result<Option<Vec<String>>>` · [Source](../../../stellar-colibri/src/transaction/failure.rs#L272)

## Function parse_transaction_failure

Report observed counters only when the ledger supplied core diagnostics. No deficits are inferred from an operation error code.

`pub fn parse_transaction_failure(tx: &TransactionEnvelope, result: Option<&TransactionResult>, meta: Option<&TransactionMeta>, diagnostics: &[DiagnosticEvent]) -> TransactionFailure` · [Source](../../../stellar-colibri/src/transaction/failure.rs#L238)

## Import Preconditions

Validity conditions, including the V2 bounds and extra signer form. Imported from `crate::xdr::Preconditions`. [Import](../../../stellar-colibri/src/transaction/mod.rs#L15)

## Function resource_fee

Resource fee from the inner or ordinary transaction, zero for a classic envelope.

`pub fn resource_fee(tx: &TransactionEnvelope) -> i64` · [Source](../../../stellar-colibri/src/transaction/mod.rs#L104)

## Constant SMART_CONTRACT_OPERATIONS

Operations that can occupy the single Soroban transaction slot.

`pub const SMART_CONTRACT_OPERATIONS: [OperationType; 3];` · [Source](../../../stellar-colibri/src/transaction/mod.rs#L58)

## Function source

Transaction source, including the fee payer on a fee bump.

`pub fn source(tx: &TransactionEnvelope) -> MuxedAccount` · [Source](../../../stellar-colibri/src/transaction/mod.rs#L72)

## Function text_memo

Encode a UTF-8 text memo, rejecting more than 28 bytes.

`pub fn text_memo(text: &str) -> Result<Memo>` · [Source](../../../stellar-colibri/src/transaction/mod.rs#L139)

## Function time_bounds

Borrow effective time bounds from any precondition or envelope version.

`pub fn time_bounds(tx: &TransactionEnvelope) -> Option<&TimeBounds>` · [Source](../../../stellar-colibri/src/transaction/mod.rs#L80)

## Import TimeBounds

Transaction validity window in Unix seconds. Imported from `crate::xdr::TimeBounds`. [Import](../../../stellar-colibri/src/transaction/mod.rs#L15)

## Function timeout_millis

Signed remaining milliseconds given `now` in Unix seconds, or `None` for no upper bound.

`pub fn timeout_millis(tx: &TransactionEnvelope, now: u64) -> Option<i128>` · [Source](../../../stellar-colibri/src/transaction/mod.rs#L100)

## Function timeout_seconds

Signed remaining lifetime. Negative values are expired and zero maxTime means unlimited.

`pub fn timeout_seconds(tx: &TransactionEnvelope, now: u64) -> Option<i128>` · [Source](../../../stellar-colibri/src/transaction/mod.rs#L93)

## Function total_fee

Total bid in stroops, taken from the outer fee payer on a fee bump.

`pub fn total_fee(tx: &TransactionEnvelope) -> i64` · [Source](../../../stellar-colibri/src/transaction/mod.rs#L116)

## Struct TransactionBuilder

A reusable transaction description. No implicit RPC requests are made when the caller supplies the source account's current sequence. Use `Self::build_at` with a fixed Unix second for deterministic time bounds. The source sequence you supply is the value currently stored in the account. Building increments it exactly once. Reusing the builder does not reserve the next sequence for a second transaction.

`pub struct TransactionBuilder` · [Source](../../../stellar-colibri/src/transaction/build.rs#L109)

| Public field | Behavior |
| --- | --- |
| [`source: MuxedAccount`](../../../stellar-colibri/src/transaction/build.rs#L111) | Transaction source, retaining a muxed ID if supplied. |
| [`sequence: Option<i64>`](../../../stellar-colibri/src/transaction/build.rs#L113) | Current account sequence. The builder increments it exactly once. |
| [`fee: TransactionFee`](../../../stellar-colibri/src/transaction/build.rs#L117) | Inclusion or total fee policy, in stroops. |
| [`memo: Memo`](../../../stellar-colibri/src/transaction/build.rs#L119) | Memo included in the signed payload. |
| [`operations: Vec<Operation>`](../../../stellar-colibri/src/transaction/build.rs#L115) | Operations in execution order. |
| [`preconditions: TransactionPreconditions`](../../../stellar-colibri/src/transaction/build.rs#L121) | Sequence, time, ledger and signer constraints. |
| [`soroban_data: Option<SorobanTransactionData>`](../../../stellar-colibri/src/transaction/build.rs#L123) | Optional extension containing the contract footprint and resource budget. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(source: impl Into<MuxedAccount>) -> Self`](../../../stellar-colibri/src/transaction/build.rs#L127) | Start an empty transaction for the supplied account. |
| [`pub fn from_address(address: &str) -> Result<Self>`](../../../stellar-colibri/src/transaction/build.rs#L139) | Parse a G or M source and start an empty transaction. |
| [`pub fn sequence(self, current: i64) -> Self`](../../../stellar-colibri/src/transaction/build.rs#L149) | Supply the account’s current sequence to skip the ledger read. |
| [`pub fn sequence_text(self, current: &str) -> Result<Self>`](../../../stellar-colibri/src/transaction/build.rs#L154) | Parse the current sequence as a signed 64-bit integer. |
| [`pub fn fee(self, fee: TransactionFee) -> Self`](../../../stellar-colibri/src/transaction/build.rs#L161) | Select a base, inclusion or total bid. |
| [`pub fn memo(self, memo: Memo) -> Self`](../../../stellar-colibri/src/transaction/build.rs#L166) | Replace the envelope memo. |
| [`pub fn operation(self, op: Operation) -> Self`](../../../stellar-colibri/src/transaction/build.rs#L171) | Append one operation, retaining its explicit source. |
| [`pub fn operations(self, ops: impl IntoIterator<Item = Operation>) -> Self`](../../../stellar-colibri/src/transaction/build.rs#L176) | Append operations in iteration order. |
| [`pub fn timeout(self, seconds: u64) -> Self`](../../../stellar-colibri/src/transaction/build.rs#L181) | Set a relative validity window in seconds. Zero removes the upper time limit. |
| [`pub fn preconditions(self, cond: TransactionPreconditions) -> Self`](../../../stellar-colibri/src/transaction/build.rs#L186) | Replace the entire validity policy, including any previously set timeout. |
| [`pub fn soroban_data(self, data: SorobanTransactionData) -> Self`](../../../stellar-colibri/src/transaction/build.rs#L191) | Attach decoded Soroban transaction data. |
| [`pub fn soroban_xdr(self, data: &str) -> Result<Self>`](../../../stellar-colibri/src/transaction/build.rs#L196) | Decode and attach a base64 Soroban transaction extension. |
| [`pub fn build_at(&self, now: u64) -> Result<TransactionEnvelope>`](../../../stellar-colibri/src/transaction/build.rs#L271) | Build without RPC. Supply a fixed timestamp for deterministic signing. |
| [`pub fn build(&self) -> Result<TransactionEnvelope>`](../../../stellar-colibri/src/transaction/build.rs#L276) | Build offline using the current clock. The current account sequence must be set. |
| [`pub async fn build_with(&self, rpc: &RpcClient) -> Result<TransactionEnvelope>`](../../../stellar-colibri/src/transaction/build.rs#L280) | Build the unsigned envelope, loading the sequence through RPC only if needed. |

## Import TransactionEnvelope

Signed or unsigned wire envelope, including fee-bump and legacy forms. Imported from `crate::xdr::TransactionEnvelope`. [Import](../../../stellar-colibri/src/transaction/mod.rs#L15)

## Struct TransactionFailure

Failure summary retaining outer and inner results separately.

`pub struct TransactionFailure` · [Source](../../../stellar-colibri/src/transaction/failure.rs#L135)

| Public field | Behavior |
| --- | --- |
| [`transaction_code: Option<String>`](../../../stellar-colibri/src/transaction/failure.rs#L138) | Outermost transaction result code, if available. |
| [`inner_transaction_code: Option<String>`](../../../stellar-colibri/src/transaction/failure.rs#L141) | Inner result code when a fee bump exposes one. |
| [`operations: Option<Vec<OperationFailure>>`](../../../stellar-colibri/src/transaction/failure.rs#L144) | Operation details when the protocol provided an operation list. |
| [`resources: Option<FailedResources>`](../../../stellar-colibri/src/transaction/failure.rs#L147) | Resource usage for envelopes carrying a Soroban resource budget. |
| [`fees: TransactionFailureFees`](../../../stellar-colibri/src/transaction/failure.rs#L149) | Fee evidence, including bids even if charges are unavailable. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/transaction/failure.rs#L133) | Write the value through a Serde serializer. |

## Struct TransactionFailureFees

Declared bids and any actual charges visible in the failure evidence, in stroops.

`pub struct TransactionFailureFees` · [Source](../../../stellar-colibri/src/transaction/failure.rs#L101)

| Public field | Behavior |
| --- | --- |
| [`declared_total_fee: String`](../../../stellar-colibri/src/transaction/failure.rs#L103) | Full fee bid including any resource component. |
| [`declared_resource_fee: String`](../../../stellar-colibri/src/transaction/failure.rs#L105) | Resource component of the bid. |
| [`declared_inclusion_fee: String`](../../../stellar-colibri/src/transaction/failure.rs#L107) | Fee bid remaining after subtracting the resource component. |
| [`charged_fee: Option<String>`](../../../stellar-colibri/src/transaction/failure.rs#L110) | Total fee reported by the ledger. |
| [`non_refundable_fee_charged: Option<String>`](../../../stellar-colibri/src/transaction/failure.rs#L113) | Nonrefundable charge from Soroban metadata. |
| [`refundable_fee_charged: Option<String>`](../../../stellar-colibri/src/transaction/failure.rs#L116) | Actual refundable fee component from Soroban metadata. |
| [`rent_fee_charged: Option<String>`](../../../stellar-colibri/src/transaction/failure.rs#L119) | Rent component of the charge. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/transaction/failure.rs#L99) | Write the value through a Serde serializer. |

## Enum TransactionFee

Exactly one fee mode is selected. All units are stroops.

`pub enum TransactionFee` · [Source](../../../stellar-colibri/src/kernel.rs#L64)

[Default implementation](../../../stellar-colibri/src/kernel.rs#L72) selects `TransactionFee::Base(100)`.

| Variant and payload | Behavior |
| --- | --- |
| [`Base(u64)`](../../../stellar-colibri/src/kernel.rs#L66) | Per-operation inclusion bid. Soroban fees are added once. |
| [`Inclusion(u64)`](../../../stellar-colibri/src/kernel.rs#L68) | Exact total inclusion bid, including any indivisible remainder. |
| [`Max(u64)`](../../../stellar-colibri/src/kernel.rs#L70) | Exact total cap, including Soroban fees. |

| Method | Behavior |
| --- | --- |
| [`pub fn from_inputs(base: Option<&str>, fee: Option<&Value>) -> Result<Self>`](../../../stellar-colibri/src/transaction/fee.rs#L42) | Parse a single legacy quoted base bid or an explicit fee object. |
| [`pub fn from_json(value: &Value, stage: FeeStage) -> Result<Self>`](../../../stellar-colibri/src/transaction/fee.rs#L55) | Decode exactly one of `base`, `inclusion` or `max` as a decimal string of stroops. |
| [`pub fn total(self, count: u32, resources: u32, stage: FeeStage) -> Result<u32>`](../../../stellar-colibri/src/transaction/fee.rs#L74) | Compute the checked total for an operation count and resource component, respecting the minimum inclusion bid. |

## Struct TransactionPreconditions

Validity restrictions for a transaction. Time-only inputs use the original time-bounds representation.

`pub struct TransactionPreconditions` · [Source](../../../stellar-colibri/src/transaction/build.rs#L9)

[Default implementation](../../../stellar-colibri/src/transaction/build.rs#L8).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`timeout_seconds: Option<u64>`](../../../stellar-colibri/src/transaction/build.rs#L12) | `None` | Relative lifetime at build time. Zero means unlimited and conflicts with explicit time bounds. |
| [`time_bounds: Option<TimeBounds>`](../../../stellar-colibri/src/transaction/build.rs#L14) | `None` | Absolute Unix-second bounds, mutually exclusive with `timeout_seconds`. |
| [`ledger_bounds: Option<LedgerBounds>`](../../../stellar-colibri/src/transaction/build.rs#L16) | `None` | Ledger window for inclusion. |
| [`min_account_sequence: Option<i64>`](../../../stellar-colibri/src/transaction/build.rs#L18) | `None` | Minimum source sequence for a transaction using relaxed sequence constraints. |
| [`min_sequence_age: Option<u64>`](../../../stellar-colibri/src/transaction/build.rs#L20) | `None` | Minimum elapsed seconds since the last sequence change. |
| [`min_sequence_ledger_gap: Option<u32>`](../../../stellar-colibri/src/transaction/build.rs#L22) | `None` | Minimum ledger gap since the last sequence change. |
| [`extra_signers: Vec<SignerKey>`](../../../stellar-colibri/src/transaction/build.rs#L24) | `Vec::new()` | Additional signer keys required by the envelope, at most two. |

| Method | Behavior |
| --- | --- |
| [`pub fn build(&self, now: u64) -> Result<Preconditions>`](../../../stellar-colibri/src/transaction/build.rs#L46) | Validate all constraints and resolve a relative timeout against `now` in Unix seconds. |

## Function unix_seconds

Whole seconds since the Unix epoch, clamped to zero for an earlier clock.

`pub fn unix_seconds() -> u64` · [Source](../../../stellar-colibri/src/transaction/mod.rs#L23)

## Function with_fee

Replace the exact bid, preserving XDR signatures. Re-sign after changing a previously signed payload.

`pub fn with_fee(tx: &TransactionEnvelope, fee: u32) -> TransactionEnvelope` · [Source](../../../stellar-colibri/src/transaction/mod.rs#L129)

## Function wrap_fee_bump

Preserve the signed inner envelope and account for the outer operation while charging the inner Soroban resources exactly once.

`pub fn wrap_fee_bump(tx: &TransactionEnvelope, fee_source: impl Into<MuxedAccount>, base: u64) -> Result<TransactionEnvelope>` · [Source](../../../stellar-colibri/src/transaction/fee.rs#L103)

## Function wrap_fee_bump_decimal

Parse a decimal or scientific-notation base bid whose value is an exact number of stroops. No floating-point conversion is performed.

`pub fn wrap_fee_bump_decimal(tx: &TransactionEnvelope, fee_source: MuxedAccount, bid: &str) -> Result<TransactionEnvelope>` · [Source](../../../stellar-colibri/src/transaction/fee.rs#L140)
