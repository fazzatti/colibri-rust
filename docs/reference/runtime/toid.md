# stellar_colibri::toid

[API reference](../README.md) · [Parse closed ledgers and operation IDs](../../guides/history.md)

Historical Stellar RPC operation IDs and one-based SEP-35 IDs. The two encodings differ by one. Parsing an RPC ID accepts reserved values used in cursors, while constructing an ID requires a real operation.

## On this page

**Struct** [`Position`](#struct-position) · [`Sep35OperationId`](#struct-sep35operationid) · [`Toid`](#struct-toid)

**Function** [`is_toid`](#function-is_toid)

## Function is_toid

True for an unsigned decimal historical ID within the signed 64-bit range.

`pub fn is_toid(id: &str) -> bool` · [Source](../../../stellar-colibri/src/toid.rs#L63)

## Struct Position

Ledger coordinates obtained by unpacking an operation identifier.

`pub struct Position` · [Source](../../../stellar-colibri/src/toid.rs#L15)

| Public field | Behavior |
| --- | --- |
| [`ledger_sequence: u32`](../../../stellar-colibri/src/toid.rs#L17) | Ledger sequence in the high 31 bits. |
| [`transaction_order: u32`](../../../stellar-colibri/src/toid.rs#L19) | Transaction ordinal within that ledger. |
| [`operation_index: u32`](../../../stellar-colibri/src/toid.rs#L21) | Operation ordinal within the transaction. |

| Trait implementation | Behavior |
| --- | --- |
| `Ord` · [`fn cmp(&self, other: &Position) -> Ordering`](../../../stellar-colibri/src/toid.rs#L14) | Compare two values using their total ordering. |

## Struct Sep35OperationId

An ID whose low bits store the one-based operation index.

`pub struct Sep35OperationId(/* private fields */);` · [Source](../../../stellar-colibri/src/toid.rs#L115)

| Method | Behavior |
| --- | --- |
| [`pub fn new(ledger: u32, transaction_order: u32, operation_index: u32) -> Result<Self>`](../../../stellar-colibri/src/toid.rs#L115) | All arguments are one-based except the ledger, which can be zero. |
| [`pub fn position(self) -> Position`](../../../stellar-colibri/src/toid.rs#L115) | Recover the ledger, transaction order and one-based operation index. |
| [`pub const fn value(self) -> u64`](../../../stellar-colibri/src/toid.rs#L115) | Return the packed integer before decimal formatting. |

| Trait implementation | Behavior |
| --- | --- |
| `Ord` · [`fn cmp(&self, other: &Sep35OperationId) -> Ordering`](../../../stellar-colibri/src/toid.rs#L115) | Compare two values using their total ordering. |
| `Display` · [`fn fmt(&self, f: &mut Formatter<'_>) -> Result`](../../../stellar-colibri/src/toid.rs#L115) | Format the value with the standard Rust display formatter. |
| `Serialize` · [`fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error>`](../../../stellar-colibri/src/toid.rs#L115) | Write the value through a Serde serializer. |
| `FromStr` · [`fn from_str(id: &str) -> Result<Self>`](../../../stellar-colibri/src/toid.rs#L128) | Parse text using `str::parse` and handle the associated error. |

**Conversions and other implementations**

- [`impl From<Sep35OperationId> for Toid`](../../../stellar-colibri/src/toid.rs#L137)
- [`impl TryFrom<Toid> for Sep35OperationId`](../../../stellar-colibri/src/toid.rs#L142)

## Struct Toid

A historical ID whose low bits store the zero-based operation index.

`pub struct Toid(/* private fields */);` · [Source](../../../stellar-colibri/src/toid.rs#L110)

| Method | Behavior |
| --- | --- |
| [`pub fn new(ledger: u32, transaction_order: u32, operation_index: u32) -> Result<Self>`](../../../stellar-colibri/src/toid.rs#L110) | All arguments are one-based except the ledger, which can be zero. |
| [`pub fn position(self) -> Position`](../../../stellar-colibri/src/toid.rs#L110) | Recover the ledger, transaction order and one-based operation index. |
| [`pub const fn value(self) -> u64`](../../../stellar-colibri/src/toid.rs#L110) | Return the packed integer before decimal formatting. |

| Trait implementation | Behavior |
| --- | --- |
| `Ord` · [`fn cmp(&self, other: &Toid) -> Ordering`](../../../stellar-colibri/src/toid.rs#L110) | Compare two values using their total ordering. |
| `Display` · [`fn fmt(&self, f: &mut Formatter<'_>) -> Result`](../../../stellar-colibri/src/toid.rs#L110) | Format the value with the standard Rust display formatter. |
| `Serialize` · [`fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error>`](../../../stellar-colibri/src/toid.rs#L110) | Write the value through a Serde serializer. |
| `FromStr` · [`fn from_str(id: &str) -> Result<Self>`](../../../stellar-colibri/src/toid.rs#L122) | Parse text using `str::parse` and handle the associated error. |

**Conversions and other implementations**

- [`impl From<Sep35OperationId> for Toid`](../../../stellar-colibri/src/toid.rs#L137)
- [`impl TryFrom<Toid> for Sep35OperationId`](../../../stellar-colibri/src/toid.rs#L142)
