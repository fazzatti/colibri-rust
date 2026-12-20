# stellar_colibri::values

[API reference](../README.md) · [Typed values, dynamic maps and specifications](../../guides/values.md)

Soroban ABI values, native Rust codecs and lossless map access. `ScVal` is the original XDR representation. `SorobanValue` handles type-safe conversions. `parse_scval` produces a convenient dynamic view of ledger data. Use `parse_entries` to preserve duplicate and mixed keys.

## On this page

**Struct** [`Bytes`](#struct-bytes) · [`EmptyTuple`](#struct-emptytuple) · [`ExecutableTag`](#struct-executabletag) · [`LedgerKeyContractInstance`](#struct-ledgerkeycontractinstance) · [`MuxedAddress`](#struct-muxedaddress) · [`RecordFields`](#struct-recordfields) · [`Symbol`](#struct-symbol)

**Enum** [`AbiResult`](#enum-abiresult) · [`Parsed`](#enum-parsed)

**Trait** [`SorobanValue`](#trait-sorobanvalue)

**Function** [`address`](#function-address) · [`address_value`](#function-address_value) · [`bytes`](#function-bytes) · [`bytes_ref`](#function-bytes_ref) · [`error_parts`](#function-error_parts) · [`exact_vector`](#function-exact_vector) · [`executable_name`](#function-executable_name) · [`integer`](#function-integer) · [`map`](#function-map) · [`map_ref`](#function-map_ref) · [`parse_entries`](#function-parse_entries) · [`parse_scval`](#function-parse_scval) · [`parse_scvals`](#function-parse_scvals) · [`parse_xdr`](#function-parse_xdr) · [`record`](#function-record) · [`record_field`](#function-record_field) · [`require_contract_value`](#function-require_contract_value) · [`schema_error`](#function-schema_error) · [`split_union`](#function-split_union) · [`string`](#function-string) · [`symbol`](#function-symbol) · [`type_name`](#function-type_name) · [`type_name_from_id`](#function-type_name_from_id) · [`union`](#function-union) · [`vector`](#function-vector) · [`vector_ref`](#function-vector_ref)

**Import** [`Duration`](#import-duration) · [`I256`](#import-i256) · [`ScAddress`](#import-scaddress) · [`ScError`](#import-scerror) · [`ScErrorCode`](#import-scerrorcode) · [`ScVal`](#import-scval) · [`TimePoint`](#import-timepoint) · [`U256`](#import-u256)

## Enum AbiResult

In the contract ABI a success is untagged and an error uses `ScVal::Error`.

`pub enum AbiResult<T, E = ScError>` · [Source](../../../stellar-colibri/src/values/typed.rs#L330)

| Variant and payload | Behavior |
| --- | --- |
| [`Ok(T)`](../../../stellar-colibri/src/values/typed.rs#L332) | Untagged success payload. |
| [`Err(E)`](../../../stellar-colibri/src/values/typed.rs#L334) | Error encoded in the protocol’s dedicated error arm. |

| Trait implementation | Behavior |
| --- | --- |
| `Ord` · [`fn cmp(&self, other: &AbiResult<T, E>) -> Ordering`](../../../stellar-colibri/src/values/typed.rs#L329) | Compare two values using their total ordering. |

**Conversions and other implementations**

- [`impl<T: SorobanValue, E: SorobanValue> SorobanValue for AbiResult<T, E>`](../../../stellar-colibri/src/values/typed.rs#L336)

## Function address

Parse a Stellar address and preserve its exact protocol discriminant.

`pub fn address(text: &str) -> Result<ScVal>` · [Source](../../../stellar-colibri/src/values/mod.rs#L55)

## Function address_value

Require an ABI-compatible address, optionally permitting a muxed account.

`pub fn address_value(value: &ScVal, muxed: bool) -> Result<ScAddress>` · [Source](../../../stellar-colibri/src/values/typed.rs#L275)

## Struct Bytes

Variable-width bytes. Arrays `[u8; N]` encode as fixed-length `BytesN`.

`pub struct Bytes(pub Vec<u8>);` · [Source](../../../stellar-colibri/src/values/typed.rs#L235)

[Default implementation](../../../stellar-colibri/src/values/typed.rs#L234).

| Trait implementation | Behavior |
| --- | --- |
| `Ord` · [`fn cmp(&self, other: &Bytes) -> Ordering`](../../../stellar-colibri/src/values/typed.rs#L234) | Compare two values using their total ordering. |

**Conversions and other implementations**

- [`impl SorobanValue for Bytes`](../../../stellar-colibri/src/values/typed.rs#L236)

## Function bytes

Encode a binary sequence as Soroban bytes.

`pub fn bytes(value: impl AsRef<[u8]>) -> Result<ScVal>` · [Source](../../../stellar-colibri/src/values/mod.rs#L51)

## Function bytes_ref

Borrow the byte payload without copying it.

`pub fn bytes_ref(value: &ScVal) -> Result<&[u8]>` · [Source](../../../stellar-colibri/src/values/typed.rs#L249)

## Import Duration

Soroban duration expressed in seconds. Imported from `crate::xdr::Duration`. [Import](../../../stellar-colibri/src/values/mod.rs#L17)

## Struct EmptyTuple

The empty ABI tuple is an empty vector. Rust unit represents ABI Void.

`pub struct EmptyTuple;` · [Source](../../../stellar-colibri/src/values/typed.rs#L491)

[Default implementation](../../../stellar-colibri/src/values/typed.rs#L490).

| Trait implementation | Behavior |
| --- | --- |
| `Ord` · [`fn cmp(&self, other: &EmptyTuple) -> Ordering`](../../../stellar-colibri/src/values/typed.rs#L490) | Compare two values using their total ordering. |

**Conversions and other implementations**

- [`impl SorobanValue for EmptyTuple`](../../../stellar-colibri/src/values/typed.rs#L492)

## Function error_parts

Preserve the contract error number or the host's error code and domain.

`pub fn error_parts(value: &ScError) -> (&'static str, u32)` · [Source](../../../stellar-colibri/src/values/parsed.rs#L165)

## Function exact_vector

Require a present vector of a specific length for tuple or union decoding.

`pub fn exact_vector(value: &ScVal, n: usize) -> Result<&[ScVal]>` · [Source](../../../stellar-colibri/src/values/typed.rs#L403)

## Function executable_name

Name the executable type, including externally referenced code.

`pub fn executable_name(v: &ContractExecutable) -> &'static str` · [Source](../../../stellar-colibri/src/values/parsed.rs#L135)

## Struct ExecutableTag

A lossless system tag. Even invalid UTF-8 bytes survive an XDR round trip. Tags can identify contract executables but cannot be used as contract arguments.

`pub struct ExecutableTag(pub Vec<u8>);` · [Source](../../../stellar-colibri/src/values/typed.rs#L518)

[Default implementation](../../../stellar-colibri/src/values/typed.rs#L517).

| Method | Behavior |
| --- | --- |
| [`pub fn new(tag: impl Into<Vec<u8>>) -> Self`](../../../stellar-colibri/src/values/typed.rs#L521) | Retain arbitrary executable tag bytes without Unicode normalization. |
| [`pub fn as_str(&self) -> Result<&str, Utf8Error>`](../../../stellar-colibri/src/values/typed.rs#L525) | Borrow a UTF-8 view when this opaque tag contains valid text. |

| Trait implementation | Behavior |
| --- | --- |
| `Ord` · [`fn cmp(&self, other: &ExecutableTag) -> Ordering`](../../../stellar-colibri/src/values/typed.rs#L517) | Compare two values using their total ordering. |

**Conversions and other implementations**

- [`impl SorobanValue for ExecutableTag`](../../../stellar-colibri/src/values/typed.rs#L529)

## Import I256

Signed 256-bit native integer for the corresponding Soroban value. Imported from `ethnum::I256`. [Import](../../../stellar-colibri/src/values/mod.rs#L23)

## Function integer

Read signed or unsigned integers and time values without losing precision.

`pub fn integer(value: &ScVal) -> Option<BigInt>` · [Source](../../../stellar-colibri/src/values/parsed.rs#L143)

## Struct LedgerKeyContractInstance

A reserved instance-storage key. Encodes with a distinct tag from Soroban void.

`pub struct LedgerKeyContractInstance;` · [Source](../../../stellar-colibri/src/values/typed.rs#L502)

[Default implementation](../../../stellar-colibri/src/values/typed.rs#L501).

| Trait implementation | Behavior |
| --- | --- |
| `Ord` · [`fn cmp(&self, other: &LedgerKeyContractInstance) -> Ordering`](../../../stellar-colibri/src/values/typed.rs#L501) | Compare two values using their total ordering. |

**Conversions and other implementations**

- [`impl SorobanValue for LedgerKeyContractInstance`](../../../stellar-colibri/src/values/typed.rs#L503)

## Function map

Sort using the protocol's signed and lexicographic key order. Duplicate keys are rejected.

`pub fn map(entries: impl IntoIterator<Item = (ScVal, ScVal)>) -> Result<ScVal>` · [Source](../../../stellar-colibri/src/values/mod.rs#L70)

## Function map_ref

Borrow a canonical map after verifying its key order.

`pub fn map_ref(value: &ScVal) -> Result<&[ScMapEntry]>` · [Source](../../../stellar-colibri/src/values/typed.rs#L362)

## Struct MuxedAddress

A contract argument that may include a muxed account ID.

`pub struct MuxedAddress(pub ScAddress);` · [Source](../../../stellar-colibri/src/values/typed.rs#L283)

| Trait implementation | Behavior |
| --- | --- |
| `Ord` · [`fn cmp(&self, other: &MuxedAddress) -> Ordering`](../../../stellar-colibri/src/values/typed.rs#L282) | Compare two values using their total ordering. |

**Conversions and other implementations**

- [`impl SorobanValue for MuxedAddress`](../../../stellar-colibri/src/values/typed.rs#L284)

## Function parse_entries

Borrow map entries without projection, canonicalization, sorting or deduplication.

`pub fn parse_entries(value: &ScVal) -> Result<&[ScMapEntry]>` · [Source](../../../stellar-colibri/src/values/parsed.rs#L69)

## Function parse_scval

Convert a raw Soroban value to a dynamic projection for inspection.

`pub fn parse_scval(value: &ScVal) -> Parsed` · [Source](../../../stellar-colibri/src/values/parsed.rs#L110)

## Function parse_scvals

Project a slice of protocol values in order.

`pub fn parse_scvals(values: &[ScVal]) -> Vec<Parsed>` · [Source](../../../stellar-colibri/src/values/parsed.rs#L97)

## Function parse_xdr

Parse an untyped XDR payload, distinguishing an unknown discriminant from malformed data in a supported arm.

`pub fn parse_xdr(bytes: &[u8]) -> Result<Parsed>` · [Source](../../../stellar-colibri/src/values/parsed.rs#L102)

## Enum Parsed

Convenient ledger and event projection. Raw XDR remains available to callers. A UTF-8 failure yields the original bytes without replacement characters.

`pub enum Parsed` · [Source](../../../stellar-colibri/src/values/parsed.rs#L14)

| Variant and payload | Behavior |
| --- | --- |
| [`Null`](../../../stellar-colibri/src/values/parsed.rs#L16) | Void or a missing optional payload. |
| [`Bool(bool)`](../../../stellar-colibri/src/values/parsed.rs#L18) | Logical value. |
| [`Integer(BigInt)`](../../../stellar-colibri/src/values/parsed.rs#L20) | Integer projected without precision loss. |
| [`Text(String)`](../../../stellar-colibri/src/values/parsed.rs#L22) | Text, including formatted identifiers and UTF-8 symbols. |
| [`Bytes(Vec<u8>)`](../../../stellar-colibri/src/values/parsed.rs#L24) | Binary data or text that could not be decoded as UTF-8. |
| [`List(Vec<Parsed>)`](../../../stellar-colibri/src/values/parsed.rs#L26) | Ordered sequence, also used for tuples and tagged unions. |
| [`Record(BTreeMap<String, Parsed>)`](../../../stellar-colibri/src/values/parsed.rs#L28) | Named fields with string keys. |
| [`Map(Vec<(Parsed, Parsed)>)`](../../../stellar-colibri/src/values/parsed.rs#L30) | Explicit key and value pairs retaining non-record key types. |

| Method | Behavior |
| --- | --- |
| [`pub fn is_record(&self) -> bool`](../../../stellar-colibri/src/values/parsed.rs#L34) | Whether this value can be accessed by field name. |
| [`pub fn is_map(&self) -> bool`](../../../stellar-colibri/src/values/parsed.rs#L38) | Whether this is an ordered map of arbitrary key and value pairs. |
| [`pub fn as_union(&self) -> Option<(&str, &[Self])>`](../../../stellar-colibri/src/values/parsed.rs#L42) | View a list beginning with text as a union tag and its remaining fields. |
| [`pub fn get(&self, name: &str) -> Option<&Self>`](../../../stellar-colibri/src/values/parsed.rs#L52) | Borrow a named record field, returning `None` for any other shape. |
| [`pub fn to_json(&self) -> Value`](../../../stellar-colibri/src/values/parsed.rs#L187) | Convert integers to arbitrary-precision JSON numbers and general maps to ordered pairs. |

| Trait implementation | Behavior |
| --- | --- |
| `Ord` · [`fn cmp(&self, other: &Parsed) -> Ordering`](../../../stellar-colibri/src/values/parsed.rs#L13) | Compare two values using their total ordering. |

## Function record

A struct represented as a canonically ordered map of symbols.

`pub fn record(fields: impl IntoIterator<Item = (impl AsRef<str>, ScVal)>) -> Result<ScVal>` · [Source](../../../stellar-colibri/src/values/mod.rs#L96)

## Function record_field

Look up a named field in an XDR record.

`pub fn record_field<'a>(entries: &'a [ScMapEntry], name: &str) -> Result<&'a ScVal>` · [Source](../../../stellar-colibri/src/values/typed.rs#L415)

## Struct RecordFields

A named ABI record, decoded once with canonical key order and validated symbol keys. A missing field is represented by Void for evolution-compatible optional fields, just like the dynamic specification codec.

`pub struct RecordFields<'a>(/* private fields */);` · [Source](../../../stellar-colibri/src/values/typed.rs#L468)

| Method | Behavior |
| --- | --- |
| [`pub fn parse(raw: &'a ScVal) -> Result<Self>`](../../../stellar-colibri/src/values/typed.rs#L471) | Index the fields of a canonical map, requiring valid symbol keys. |
| [`pub fn get<T: SorobanValue>(&self, name: &str) -> Result<T>`](../../../stellar-colibri/src/values/typed.rs#L485) | Decode a named field, presenting absent fields as void to support optional additions. |

## Function require_contract_value

Valid contract arguments exclude ledger-only values, absent wire containers, invalid symbols, unordered maps and unsupported address variants.

`pub fn require_contract_value(value: &ScVal) -> Result<()>` · [Source](../../../stellar-colibri/src/values/mod.rs#L113)

## Import ScAddress

Soroban address union used by token calls and authorization entries. Imported from `crate::xdr::ScAddress`. [Import](../../../stellar-colibri/src/values/mod.rs#L17)

## Import ScError

Tagged Soroban error with a contract code or host error category. Imported from `crate::xdr::ScError`. [Import](../../../stellar-colibri/src/values/mod.rs#L17)

## Import ScErrorCode

Protocol error code used by host error categories. Imported from `crate::xdr::ScErrorCode`. [Import](../../../stellar-colibri/src/values/mod.rs#L17)

## Function schema_error

Construct a schema-definition error for a custom Soroban codec.

`pub fn schema_error(message: impl Into<String>) -> ColibriError` · [Source](../../../stellar-colibri/src/values/mod.rs#L38)

## Import ScVal

The tagged XDR value passed across a Soroban contract boundary. Imported from `crate::xdr::ScVal`. [Import](../../../stellar-colibri/src/values/mod.rs#L17)

## Trait SorobanValue

Bidirectional Soroban conversion. Implement this for an application-defined contract type or use the generated implementations from the binding generator.

`pub trait SorobanValue: Sized` · [Source](../../../stellar-colibri/src/values/typed.rs#L14)

| Method | Behavior |
| --- | --- |
| [`fn to_scval(&self) -> Result<ScVal>`](../../../stellar-colibri/src/values/typed.rs#L16) | Encode this native value with its exact ABI representation. |
| [`fn from_scval(value: &ScVal) -> Result<Self>`](../../../stellar-colibri/src/values/typed.rs#L18) | Check and decode a borrowed Soroban value. |
| [`fn to_xdr(&self) -> Result<Vec<u8>>`](../../../stellar-colibri/src/values/typed.rs#L20) | Serialize the value’s Soroban representation as binary XDR. |
| [`fn from_xdr(bytes: &[u8]) -> Result<Self>`](../../../stellar-colibri/src/values/typed.rs#L26) | Decode binary XDR and require the expected ABI type. |
| [`fn to_hex(&self) -> Result<String>`](../../../stellar-colibri/src/values/typed.rs#L32) | Serialize the Soroban XDR as hexadecimal text. |
| [`fn from_hex(text: &str) -> Result<Self>`](../../../stellar-colibri/src/values/typed.rs#L38) | Decode a hexadecimal XDR value and check its type. |
| [`fn to_base64(&self) -> Result<String>`](../../../stellar-colibri/src/values/typed.rs#L44) | Serialize the Soroban XDR as standard base64. |
| [`fn from_base64(text: &str) -> Result<Self>`](../../../stellar-colibri/src/values/typed.rs#L50) | Decode a base64 XDR value and check its type. |

**Available implementations**

- [`impl SorobanValue for ()`](../../../stellar-colibri/src/values/typed.rs#L146)
- [`impl SorobanValue for AccountId`](../../../stellar-colibri/src/values/typed.rs#L292)
- [`impl SorobanValue for Bytes`](../../../stellar-colibri/src/values/typed.rs#L236)
- [`impl SorobanValue for ContractId`](../../../stellar-colibri/src/values/typed.rs#L303)
- [`impl SorobanValue for Duration`](../../../stellar-colibri/src/values/typed.rs#L139)
- [`impl SorobanValue for EmptyTuple`](../../../stellar-colibri/src/values/typed.rs#L492)
- [`impl SorobanValue for ExecutableTag`](../../../stellar-colibri/src/values/typed.rs#L529)
- [`impl SorobanValue for I256`](../../../stellar-colibri/src/values/typed.rs#L217)
- [`impl SorobanValue for LedgerKeyContractInstance`](../../../stellar-colibri/src/values/typed.rs#L503)
- [`impl SorobanValue for MuxedAddress`](../../../stellar-colibri/src/values/typed.rs#L284)
- [`impl SorobanValue for ScAddress`](../../../stellar-colibri/src/values/typed.rs#L266)
- [`impl SorobanValue for ScBytes`](../../../stellar-colibri/src/values/typed.rs#L142)
- [`impl SorobanValue for ScContractInstance`](../../../stellar-colibri/src/values/typed.rs#L143)
- [`impl SorobanValue for ScError`](../../../stellar-colibri/src/values/typed.rs#L140)
- [`impl SorobanValue for ScNonceKey`](../../../stellar-colibri/src/values/typed.rs#L144)
- [`impl SorobanValue for ScString`](../../../stellar-colibri/src/values/typed.rs#L141)
- [`impl SorobanValue for ScVal`](../../../stellar-colibri/src/values/typed.rs#L109)
- [`impl SorobanValue for String`](../../../stellar-colibri/src/values/typed.rs#L219)
- [`impl SorobanValue for Symbol`](../../../stellar-colibri/src/values/typed.rs#L98)
- [`impl SorobanValue for TimePoint`](../../../stellar-colibri/src/values/typed.rs#L138)
- [`impl SorobanValue for U256`](../../../stellar-colibri/src/values/typed.rs#L216)
- [`impl SorobanValue for bool`](../../../stellar-colibri/src/values/typed.rs#L133)
- [`impl SorobanValue for i128`](../../../stellar-colibri/src/values/typed.rs#L168)
- [`impl SorobanValue for i32`](../../../stellar-colibri/src/values/typed.rs#L135)
- [`impl SorobanValue for i64`](../../../stellar-colibri/src/values/typed.rs#L137)
- [`impl SorobanValue for u128`](../../../stellar-colibri/src/values/typed.rs#L157)
- [`impl SorobanValue for u32`](../../../stellar-colibri/src/values/typed.rs#L134)
- [`impl SorobanValue for u64`](../../../stellar-colibri/src/values/typed.rs#L136)
- [`impl<A: SorobanValue, B: SorobanValue, C: SorobanValue, D: SorobanValue, E: SorobanValue, F: SorobanValue, G: SorobanValue, H: SorobanValue, J: SorobanValue, K: SorobanValue, L: SorobanValue, M: SorobanValue> SorobanValue for (A, B, C, D, E, F, G, H, J, K, L, M)`](../../../stellar-colibri/src/values/typed.rs#L454)
- [`impl<A: SorobanValue, B: SorobanValue, C: SorobanValue, D: SorobanValue, E: SorobanValue, F: SorobanValue, G: SorobanValue, H: SorobanValue, J: SorobanValue, K: SorobanValue, L: SorobanValue> SorobanValue for (A, B, C, D, E, F, G, H, J, K, L)`](../../../stellar-colibri/src/values/typed.rs#L453)
- [`impl<A: SorobanValue, B: SorobanValue, C: SorobanValue, D: SorobanValue, E: SorobanValue, F: SorobanValue, G: SorobanValue, H: SorobanValue, J: SorobanValue, K: SorobanValue> SorobanValue for (A, B, C, D, E, F, G, H, J, K)`](../../../stellar-colibri/src/values/typed.rs#L452)
- [`impl<A: SorobanValue, B: SorobanValue, C: SorobanValue, D: SorobanValue, E: SorobanValue, F: SorobanValue, G: SorobanValue, H: SorobanValue, J: SorobanValue> SorobanValue for (A, B, C, D, E, F, G, H, J)`](../../../stellar-colibri/src/values/typed.rs#L451)
- [`impl<A: SorobanValue, B: SorobanValue, C: SorobanValue, D: SorobanValue, E: SorobanValue, F: SorobanValue, G: SorobanValue, H: SorobanValue> SorobanValue for (A, B, C, D, E, F, G, H)`](../../../stellar-colibri/src/values/typed.rs#L450)
- [`impl<A: SorobanValue, B: SorobanValue, C: SorobanValue, D: SorobanValue, E: SorobanValue, F: SorobanValue, G: SorobanValue> SorobanValue for (A, B, C, D, E, F, G)`](../../../stellar-colibri/src/values/typed.rs#L449)
- [`impl<A: SorobanValue, B: SorobanValue, C: SorobanValue, D: SorobanValue, E: SorobanValue, F: SorobanValue> SorobanValue for (A, B, C, D, E, F)`](../../../stellar-colibri/src/values/typed.rs#L448)
- [`impl<A: SorobanValue, B: SorobanValue, C: SorobanValue, D: SorobanValue, E: SorobanValue> SorobanValue for (A, B, C, D, E)`](../../../stellar-colibri/src/values/typed.rs#L447)
- [`impl<A: SorobanValue, B: SorobanValue, C: SorobanValue, D: SorobanValue> SorobanValue for (A, B, C, D)`](../../../stellar-colibri/src/values/typed.rs#L446)
- [`impl<A: SorobanValue, B: SorobanValue, C: SorobanValue> SorobanValue for (A, B, C)`](../../../stellar-colibri/src/values/typed.rs#L445)
- [`impl<A: SorobanValue, B: SorobanValue> SorobanValue for (A, B)`](../../../stellar-colibri/src/values/typed.rs#L444)
- [`impl<A: SorobanValue> SorobanValue for (A,)`](../../../stellar-colibri/src/values/typed.rs#L443)
- [`impl<K: SorobanValue + Ord, V: SorobanValue> SorobanValue for BTreeMap<K, V>`](../../../stellar-colibri/src/values/typed.rs#L379)
- [`impl<T: SorobanValue, E: SorobanValue> SorobanValue for AbiResult<T, E>`](../../../stellar-colibri/src/values/typed.rs#L336)
- [`impl<T: SorobanValue> SorobanValue for Box<T>`](../../../stellar-colibri/src/values/typed.rs#L394)
- [`impl<T: SorobanValue> SorobanValue for Option<T>`](../../../stellar-colibri/src/values/typed.rs#L314)
- [`impl<T: SorobanValue> SorobanValue for Vec<T>`](../../../stellar-colibri/src/values/typed.rs#L368)
- [`impl<const N: usize> SorobanValue for [u8; N]`](../../../stellar-colibri/src/values/typed.rs#L255)

## Function split_union

Read a tagged vector as a symbol and its positional payload.

`pub fn split_union(value: &ScVal) -> Result<(Symbol, &[ScVal])>` · [Source](../../../stellar-colibri/src/values/typed.rs#L425)

## Function string

Encode UTF-8 text using the string discriminant.

`pub fn string(text: impl Into<String>) -> Result<ScVal>` · [Source](../../../stellar-colibri/src/values/mod.rs#L47)

## Struct Symbol

A Soroban symbol. This is encoded differently from a string.

`pub struct Symbol(/* private fields */);` · [Source](../../../stellar-colibri/src/values/typed.rs#L66)

| Method | Behavior |
| --- | --- |
| [`pub fn new(text: &str) -> Result<Self>`](../../../stellar-colibri/src/values/typed.rs#L70) | Require a valid symbol alphabet and an encoded length of at most 32 bytes. |
| [`pub fn as_str(&self) -> &str`](../../../stellar-colibri/src/values/typed.rs#L79) | Borrow the validated ASCII symbol. |
| [`pub fn into_inner(self) -> ScSymbol`](../../../stellar-colibri/src/values/typed.rs#L83) | Consume the symbol and retain its original XDR representation. |

| Trait implementation | Behavior |
| --- | --- |
| `Ord` · [`fn cmp(&self, other: &Symbol) -> Ordering`](../../../stellar-colibri/src/values/typed.rs#L65) | Compare two values using their total ordering. |
| `Display` · [`fn fmt(&self, f: &mut Formatter<'_>) -> Result`](../../../stellar-colibri/src/values/typed.rs#L88) | Format the value with the standard Rust display formatter. |
| `FromStr` · [`fn from_str(s: &str) -> Result<Self>`](../../../stellar-colibri/src/values/typed.rs#L94) | Parse text using `str::parse` and handle the associated error. |

**Conversions and other implementations**

- [`impl SorobanValue for Symbol`](../../../stellar-colibri/src/values/typed.rs#L98)

## Function symbol

Validate and encode a Soroban symbol with a maximum of 32 bytes.

`pub fn symbol(text: &str) -> Result<ScVal>` · [Source](../../../stellar-colibri/src/values/mod.rs#L43)

## Import TimePoint

Soroban timestamp expressed in Unix seconds. Imported from `crate::xdr::TimePoint`. [Import](../../../stellar-colibri/src/values/mod.rs#L17)

## Function type_name

A stable Colibri label corresponding to each XDR discriminant.

`pub fn type_name(value: &ScVal) -> &'static str` · [Source](../../../stellar-colibri/src/values/mod.rs#L161)

## Function type_name_from_id

Look up the Soroban value type name from its numeric identifier.

`pub fn type_name_from_id(id: i32) -> Result<&'static str>` · [Source](../../../stellar-colibri/src/values/mod.rs#L165)

## Import U256

Unsigned 256-bit native integer for the corresponding Soroban value. Imported from `ethnum::U256`. [Import](../../../stellar-colibri/src/values/mod.rs#L23)

## Function union

A discriminated union, consisting of a symbol followed by variant fields.

`pub fn union(tag: &str, values: Vec<ScVal>) -> Result<ScVal>` · [Source](../../../stellar-colibri/src/values/mod.rs#L104)

## Function vector

A vector with an actual XDR payload, including when empty.

`pub fn vector(values: Vec<ScVal>) -> Result<ScVal>` · [Source](../../../stellar-colibri/src/values/mod.rs#L62)

## Function vector_ref

Borrow a present vector payload, including an empty vector.

`pub fn vector_ref(value: &ScVal) -> Result<&[ScVal]>` · [Source](../../../stellar-colibri/src/values/typed.rs#L355)
