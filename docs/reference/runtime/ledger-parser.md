# stellar_colibri::ledger_parser

[API reference](../README.md) · [Parse closed ledgers and operation IDs](../../guides/history.md)

Lazy RPC ledger parsing with borrowed transaction and operation views. Without a network identity only the processing results are available. With a passphrase, transaction hashes establish a one-to-one association between those results and the transaction set, including parallel phases.

## On this page

**Type alias** [`Operation`](#type-alias-operation) · [`Transaction`](#type-alias-transaction)

**Struct** [`Ledger`](#struct-ledger) · [`LedgerOperation`](#struct-ledgeroperation) · [`LedgerTransaction`](#struct-ledgertransaction) · [`RpcLedgerEntry`](#struct-rpcledgerentry)

**Function** [`decode_envelope`](#function-decode_envelope) · [`decode_metadata`](#function-decode_metadata) · [`decode_metadata_base64`](#function-decode_metadata_base64) · [`decode_operation`](#function-decode_operation) · [`match_transaction_envelopes`](#function-match_transaction_envelopes) · [`operation_body`](#function-operation_body) · [`operation_type`](#function-operation_type) · [`transaction_envelopes`](#function-transaction_envelopes)

## Function decode_envelope

Decode a native envelope at an untrusted byte boundary.

`pub fn decode_envelope(bytes: &[u8]) -> Result<TransactionEnvelope>` · [Source](../../../stellar-colibri/src/ledger_parser/bodies.rs#L4)

## Function decode_metadata

Decode binary V0, V1 or V2 close metadata and distinguish unsupported versions.

`pub fn decode_metadata(bytes: &[u8]) -> Result<LedgerCloseMeta>` · [Source](../../../stellar-colibri/src/ledger_parser/mod.rs#L94)

## Function decode_metadata_base64

Decode a base64 ledger with a configurable byte limit, capped by the process-wide XDR bound. Reject oversized responses before allocating.

`pub fn decode_metadata_base64(text: &str, limit: usize) -> Result<LedgerCloseMeta>` · [Source](../../../stellar-colibri/src/ledger_parser/mod.rs#L81)

## Function decode_operation

Decode an operation independently of its parent transaction.

`pub fn decode_operation(bytes: &[u8], index: usize) -> Result<Operation>` · [Source](../../../stellar-colibri/src/ledger_parser/bodies.rs#L14)

## Struct Ledger

Clones share lazy XDR and the association index. Decoding releases the input base64 string, and errors are cached just like successful results.

`pub struct Ledger(/* private fields */);` · [Source](../../../stellar-colibri/src/ledger_parser/mod.rs#L59)

| Method | Behavior |
| --- | --- |
| [`pub fn transactions(&self) -> Result<Vec<LedgerTransaction<'_>>>`](../../../stellar-colibri/src/ledger_parser/matching.rs#L98) | Borrowing views share a single decoded ledger. The index stores offsets only. |
| [`pub fn transaction_count(&self) -> Result<usize>`](../../../stellar-colibri/src/ledger_parser/matching.rs#L112) | Count applied transactions after any requested network association check. |
| [`pub fn get_transaction(&self, index: usize) -> Result<Option<LedgerTransaction<'_>>>`](../../../stellar-colibri/src/ledger_parser/matching.rs#L118) | Borrow a transaction in result order, returning `None` for an index past the end. |
| [`pub fn from_json(entry: Value, passphrase: Option<&str>) -> Result<Self>`](../../../stellar-colibri/src/ledger_parser/mod.rs#L105) | Parse a `getLedgers` row with a string or numeric close time. |
| [`pub fn from_entry(entry: RpcLedgerEntry, passphrase: Option<&str>) -> Result<Self>`](../../../stellar-colibri/src/ledger_parser/mod.rs#L114) | Retain the header and metadata for lazy decoding. Provide a passphrase to match transaction envelopes by hash. |
| [`pub fn from_native(header: LedgerHeaderHistoryEntry, meta: LedgerCloseMeta, passphrase: Option<&str>) -> Result<Self>`](../../../stellar-colibri/src/ledger_parser/mod.rs#L132) | Accept native parts directly, deriving the ledger identity from the header. |
| [`pub fn from_bytes(header: &[u8], meta: &[u8], passphrase: Option<&str>) -> Result<Self>`](../../../stellar-colibri/src/ledger_parser/mod.rs#L147) | Decode binary header and metadata inputs and derive the summary from the header. |
| [`pub fn sequence(&self) -> u32`](../../../stellar-colibri/src/ledger_parser/mod.rs#L176) | Ledger sequence without forcing metadata decoding. |
| [`pub fn hash(&self) -> &str`](../../../stellar-colibri/src/ledger_parser/mod.rs#L180) | Borrow the hexadecimal ledger hash. |
| [`pub fn ledger_close_time(&self) -> i64`](../../../stellar-colibri/src/ledger_parser/mod.rs#L184) | Unix time in whole seconds. |
| [`pub fn closed_at(&self) -> OffsetDateTime`](../../../stellar-colibri/src/ledger_parser/mod.rs#L188) | Close instant in UTC. |
| [`pub fn header_entry(&self) -> Result<&LedgerHeaderHistoryEntry>`](../../../stellar-colibri/src/ledger_parser/mod.rs#L192) | Decode and borrow the cached header history entry. |
| [`pub fn header(&self) -> Result<&LedgerHeader>`](../../../stellar-colibri/src/ledger_parser/mod.rs#L196) | Borrow the network header without its outer hash. |
| [`pub fn meta(&self) -> Result<&LedgerCloseMeta>`](../../../stellar-colibri/src/ledger_parser/mod.rs#L200) | Decode and borrow the shared close metadata. |
| [`pub fn version(&self) -> Result<i32>`](../../../stellar-colibri/src/ledger_parser/mod.rs#L204) | Close metadata format version, independent of the network protocol version. |
| [`pub fn previous_ledger_hash(&self) -> Result<String>`](../../../stellar-colibri/src/ledger_parser/mod.rs#L208) | Read the previous ledger’s hexadecimal hash from the header. |
| [`pub fn total_coins(&self) -> Result<i64>`](../../../stellar-colibri/src/ledger_parser/mod.rs#L212) | Total native supply in stroops at close. |
| [`pub fn fee_pool(&self) -> Result<i64>`](../../../stellar-colibri/src/ledger_parser/mod.rs#L216) | Fee pool balance in stroops at close. |
| [`pub fn protocol_version(&self) -> Result<u32>`](../../../stellar-colibri/src/ledger_parser/mod.rs#L220) | Protocol version recorded in the header. |
| [`pub fn to_json(&self) -> Result<Value>`](../../../stellar-colibri/src/ledger_parser/mod.rs#L224) | Produce a ledger summary, decoding the header and counting transactions on demand. |

## Struct LedgerOperation

Operation borrowing its XDR and parent transaction.

`pub struct LedgerOperation<'a>` · [Source](../../../stellar-colibri/src/ledger_parser/views.rs#L165)

| Public field | Behavior |
| --- | --- |
| [`index: usize`](../../../stellar-colibri/src/ledger_parser/views.rs#L168) | Zero-based operation position. |

| Method | Behavior |
| --- | --- |
| [`pub fn from_xdr(transaction: LedgerTransaction<'a>, raw: &'a Operation, index: isize) -> Result<Self>`](../../../stellar-colibri/src/ledger_parser/views.rs#L173) | Create a view from a native operation and its parent transaction. |
| [`pub fn parent_transaction(self) -> LedgerTransaction<'a>`](../../../stellar-colibri/src/ledger_parser/views.rs#L188) | Return the originating transaction view. |
| [`pub fn operation_type(self) -> OperationType`](../../../stellar-colibri/src/ledger_parser/views.rs#L192) | Read the exact XDR operation discriminant. |
| [`pub fn source_account(self) -> Result<MuxedAccount>`](../../../stellar-colibri/src/ledger_parser/views.rs#L196) | Return an explicit operation source or the underlying transaction’s source. |
| [`pub fn to_operation(self) -> &'a Operation`](../../../stellar-colibri/src/ledger_parser/views.rs#L203) | Original XDR with fully typed discriminated variants. No round-trip or scale conversion. |
| [`pub fn body(self) -> Result<Value>`](../../../stellar-colibri/src/ledger_parser/views.rs#L207) | Human-readable body with monetary fields in integer stroops. |
| [`pub fn decimal_body(self) -> Result<Value>`](../../../stellar-colibri/src/ledger_parser/views.rs#L211) | A presentation view with seven-place decimal amounts. |
| [`pub fn to_json(self) -> Result<Value>`](../../../stellar-colibri/src/ledger_parser/views.rs#L215) | Project the operation, effective source and decoded body to JSON. |

## Struct LedgerTransaction

Result, metadata and (on a network-bound ledger) matched envelope.

`pub struct LedgerTransaction<'a>` · [Source](../../../stellar-colibri/src/ledger_parser/views.rs#L5)

| Public field | Behavior |
| --- | --- |
| [`index: usize`](../../../stellar-colibri/src/ledger_parser/views.rs#L8) | Zero-based position among applied transactions. |
| [`result: &'a TransactionResultPair`](../../../stellar-colibri/src/ledger_parser/views.rs#L10) | Result paired with its network transaction hash. |
| [`meta: &'a TransactionMeta`](../../../stellar-colibri/src/ledger_parser/views.rs#L12) | Application metadata for this transaction. |

| Method | Behavior |
| --- | --- |
| [`pub fn from_meta(ledger: &'a Ledger, row: &'a TransactionResultMeta, index: isize) -> Result<Self>`](../../../stellar-colibri/src/ledger_parser/views.rs#L32) | Create a result-only view without an associated envelope. |
| [`pub fn from_meta_with_envelope(ledger: &'a Ledger, row: &'a TransactionResultMeta, envelope: &'a TransactionEnvelope, index: isize) -> Result<Self>`](../../../stellar-colibri/src/ledger_parser/views.rs#L41) | This constructor accepts an already matched pair. To verify the association by hash, supply the network to `Ledger::from_entry` instead. |
| [`pub fn from_parts(ledger: &'a Ledger, result: &'a TransactionResultPair, meta: &'a TransactionMeta, envelope: Option<&'a TransactionEnvelope>, index: isize) -> Result<Self>`](../../../stellar-colibri/src/ledger_parser/views.rs#L57) | Construct a borrowed view from individual protocol records and a nonnegative index. |
| [`pub fn parent_ledger(self) -> &'a Ledger`](../../../stellar-colibri/src/ledger_parser/views.rs#L69) | Borrow the ledger that owns this view. |
| [`pub fn hash(self) -> String`](../../../stellar-colibri/src/ledger_parser/views.rs#L73) | Return the transaction hash as hexadecimal text. |
| [`pub fn fee(self) -> i64`](../../../stellar-colibri/src/ledger_parser/views.rs#L77) | Actual charged fee in stroops. |
| [`pub fn result_code(self) -> TransactionResultCode`](../../../stellar-colibri/src/ledger_parser/views.rs#L81) | Outermost transaction result code. |
| [`pub fn successful(self) -> bool`](../../../stellar-colibri/src/ledger_parser/views.rs#L85) | Whether the transaction succeeded, including the inner result of a fee bump. |
| [`pub fn has_envelope(self) -> bool`](../../../stellar-colibri/src/ledger_parser/views.rs#L92) | Whether an envelope was matched or supplied. |
| [`pub fn to_envelope(self) -> Result<&'a TransactionEnvelope>`](../../../stellar-colibri/src/ledger_parser/views.rs#L96) | Require and borrow the original signed envelope. |
| [`pub fn source_account(self) -> Result<MuxedAccount>`](../../../stellar-colibri/src/ledger_parser/views.rs#L105) | The effective operation source is the inner source on fee bumps. |
| [`pub fn fee_source(self) -> Result<MuxedAccount>`](../../../stellar-colibri/src/ledger_parser/views.rs#L115) | Return the account paying the fee, including the outer payer for a fee bump. |
| [`pub fn sequence(self) -> Result<i64>`](../../../stellar-colibri/src/ledger_parser/views.rs#L121) | Return the sequence of the executable transaction. |
| [`pub fn operations(self) -> Result<impl ExactSizeIterator<Item = LedgerOperation<'a>> + 'a>`](../../../stellar-colibri/src/ledger_parser/views.rs#L132) | Borrow operations in execution order without allocating a list. |
| [`pub fn operation_count(self) -> Result<usize>`](../../../stellar-colibri/src/ledger_parser/views.rs#L145) | Count operations in the associated envelope. |
| [`pub fn get_operation(self, index: usize) -> Result<Option<LedgerOperation<'a>>>`](../../../stellar-colibri/src/ledger_parser/views.rs#L149) | Select one operation by its zero-based position. |
| [`pub fn to_json(self) -> Result<Value>`](../../../stellar-colibri/src/ledger_parser/views.rs#L153) | Serialize the transaction summary with decimal string fees and sequence. |

## Function match_transaction_envelopes

Match envelopes to result hashes using the network passphrase, independent of set order.

`pub fn match_transaction_envelopes<'a>(hashes: &[Hash], envelopes: &'a [TransactionEnvelope], passphrase: &str) -> Result<Vec<&'a TransactionEnvelope>>` · [Source](../../../stellar-colibri/src/ledger_parser/matching.rs#L70)

## Type alias Operation

Short name for a borrowed operation in a decoded transaction.

`pub type Operation<'a> = LedgerOperation<'a>;` · [Source](../../../stellar-colibri/src/ledger_parser/mod.rs#L27)

## Function operation_body

Monetary fields are strings so JSON never rounds an integer for a browser. Protocol-specific nested fields retain their native Stellar XDR JSON shapes.

`pub fn operation_body(body: &OperationBody) -> Result<Value>` · [Source](../../../stellar-colibri/src/ledger_parser/bodies.rs#L124)

## Function operation_type

Obtain the protocol operation type for a native operation.

`pub fn operation_type(discriminant: i32) -> Result<OperationType>` · [Source](../../../stellar-colibri/src/ledger_parser/bodies.rs#L18)

## Struct RpcLedgerEntry

The base64 form returned by `getLedgers`.

`pub struct RpcLedgerEntry` · [Source](../../../stellar-colibri/src/ledger_parser/mod.rs#L34)

| Public field | Behavior |
| --- | --- |
| [`sequence: u32`](../../../stellar-colibri/src/ledger_parser/mod.rs#L36) | Positive ledger sequence supplied by RPC. |
| [`hash: String`](../../../stellar-colibri/src/ledger_parser/mod.rs#L38) | Ledger identity in hexadecimal. |
| [`ledger_close_time: String`](../../../stellar-colibri/src/ledger_parser/mod.rs#L40) | Unix close time as a decimal string. |
| [`header_xdr: String`](../../../stellar-colibri/src/ledger_parser/mod.rs#L42) | Base64 XDR ledger header history entry. |
| [`metadata_xdr: String`](../../../stellar-colibri/src/ledger_parser/mod.rs#L44) | Base64 XDR close metadata. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/ledger_parser/mod.rs#L32) | Write the value through a Serde serializer. |

## Type alias Transaction

Short name for a borrowed transaction in a decoded ledger.

`pub type Transaction<'a> = LedgerTransaction<'a>;` · [Source](../../../stellar-colibri/src/ledger_parser/mod.rs#L25)

## Function transaction_envelopes

Traverse legacy, sequential and parallel transaction sets in envelope order.

`pub fn transaction_envelopes(meta: &LedgerCloseMeta) -> impl Iterator<Item = &TransactionEnvelope>` · [Source](../../../stellar-colibri/src/ledger_parser/matching.rs#L32)
