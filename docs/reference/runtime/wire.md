# stellar_colibri::wire

[API reference](../README.md) · [XDR, validation and diagnostic data](../../guides/encoding.md)

Bounded XDR codecs. Explicit limits prevent unbounded reads from a server.

## Modules

| Module | Purpose |
| --- | --- |
| [`diagnostics`](wire-diagnostics.md) | Typed diagnostics for adapters that read untyped XDR data. These constructors also work for RPC and wallet libraries using a different XDR representation. Include only public data when creating diagnostic metadata. |

## On this page

**Enum** [`XdrInput`](#enum-xdrinput)

**Function** [`base64`](#function-base64) · [`decode`](#function-decode) · [`encode`](#function-encode) · [`from_base64`](#function-from_base64) · [`from_hex`](#function-from_hex) · [`from_hex_with_limit`](#function-from_hex_with_limit) · [`limits`](#function-limits) · [`soft_xdr`](#function-soft_xdr) · [`to_hex`](#function-to_hex)

**Constant** [`MAX_XDR_BYTES`](#constant-max_xdr_bytes)

## Function base64

Serialize a protocol value to standard base64 XDR.

`pub fn base64<T: WriteXdr>(value: &T) -> Result<String>` · [Source](../../../stellar-colibri/src/wire.rs#L23)

## Function decode

Decode one complete bounded value and reject trailing bytes.

`pub fn decode<T: ReadXdr>(data: impl AsRef<[u8]>) -> Result<T>` · [Source](../../../stellar-colibri/src/wire.rs#L31)

## Function encode

Serialize a protocol value to bounded binary XDR.

`pub fn encode<T: WriteXdr>(value: &T) -> Result<Vec<u8>>` · [Source](../../../stellar-colibri/src/wire.rs#L19)

## Function from_base64

Decode standard base64 followed by one bounded XDR value.

`pub fn from_base64<T: ReadXdr>(data: impl AsRef<str>) -> Result<T>` · [Source](../../../stellar-colibri/src/wire.rs#L35)

## Function from_hex

Read hex XDR subject to the standard byte limit.

`pub fn from_hex<T: ReadXdr>(text: &str) -> Result<T>` · [Source](../../../stellar-colibri/src/wire.rs#L44)

## Function from_hex_with_limit

Apply a smaller application limit before allocating the decoded bytes.

`pub fn from_hex_with_limit<T: ReadXdr>(text: &str, maximum: usize) -> Result<T>` · [Source](../../../stellar-colibri/src/wire.rs#L49)

## Function limits

Construct the SDK’s default depth and byte limits.

`pub const fn limits() -> Limits` · [Source](../../../stellar-colibri/src/wire.rs#L11)

## Constant MAX_XDR_BYTES

Default maximum binary size for one XDR value, 64 MiB.

`pub const MAX_XDR_BYTES: usize = _; // 67_108_864usize` · [Source](../../../stellar-colibri/src/wire.rs#L9)

## Function soft_xdr

Best effort XDR for diagnostic output. Use `base64()` for protocol messages.

`pub fn soft_xdr<E>(convert: impl FnOnce() -> Result<String, E>) -> String` · [Source](../../../stellar-colibri/src/wire.rs#L83)

## Function to_hex

Hexadecimal XDR with lowercase digits.

`pub fn to_hex<T: WriteXdr>(value: &T) -> Result<String>` · [Source](../../../stellar-colibri/src/wire.rs#L39)

## Enum XdrInput

Dynamic input for a typed object, bytes, base64 or hexadecimal XDR.

`pub enum XdrInput<'a, T>` · [Source](../../../stellar-colibri/src/wire.rs#L61)

| Variant and payload | Behavior |
| --- | --- |
| [`Value(T)`](../../../stellar-colibri/src/wire.rs#L63) | An already decoded value, moved without serialization. |
| [`Bytes(&'a [u8])`](../../../stellar-colibri/src/wire.rs#L65) | Binary XDR for the requested type. |
| [`Base64(&'a str)`](../../../stellar-colibri/src/wire.rs#L67) | Standard base64 representation of the XDR bytes. |
| [`Hex(&'a str)`](../../../stellar-colibri/src/wire.rs#L69) | Hexadecimal representation of the XDR bytes. |

| Method | Behavior |
| --- | --- |
| [`pub fn resolve(self) -> Result<T>`](../../../stellar-colibri/src/wire.rs#L73) | Return the supplied value or decode its indicated representation. |
