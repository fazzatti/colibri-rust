# stellar_colibri::validation

[API reference](../README.md) · [XDR, validation and diagnostic data](../../guides/encoding.md)

Shape checks for untyped inputs. Use the typed constructors to validate checksums, numeric ranges and network configuration before signing.

## On this page

**Function** [`is_alphanumeric`](#function-is_alphanumeric) · [`is_defined`](#function-is_defined) · [`is_domain`](#function-is_domain) · [`is_muxed_id`](#function-is_muxed_id) · [`is_network_config`](#function-is_network_config) · [`is_signing_threshold`](#function-is_signing_threshold) · [`is_wasm_hash`](#function-is_wasm_hash)

**Import** [`Value`](#import-value)

## Re-exports

| Also available here | Definition |
| --- | --- |
| `is_bounded` | [`stellar_colibri::helpers::is_bounded`](helpers.md#function-is_bounded) |
| `is_event_id` | [`stellar_colibri::event::is_event_id`](event.md#function-is_event_id) |
| `is_non_blank` | [`stellar_colibri::helpers::is_non_blank`](helpers.md#function-is_non_blank) |
| `is_truthy` | [`stellar_colibri::helpers::is_truthy`](helpers.md#function-is_truthy) |
| `StrKeyType` | [`stellar_colibri::strkey::StrKeyType`](strkey.md#enum-strkeytype) |

## Function is_alphanumeric

Non-empty ASCII letters and digits, as in classic asset codes.

`pub fn is_alphanumeric(text: &str) -> bool` · [Source](../../../stellar-colibri/src/validation.rs#L48)

## Function is_defined

A non-null JSON scalar or container. Represent a missing key with `Option`.

`pub fn is_defined(value: &Value) -> bool` · [Source](../../../stellar-colibri/src/validation.rs#L13)

## Function is_domain

The Colibri ASCII domain pattern. This is a format hint for forms and does not resolve the name or authorize an HTTP request.

`pub fn is_domain(text: &str) -> bool` · [Source](../../../stellar-colibri/src/validation.rs#L54)

## Function is_muxed_id

Test a legacy decimal ID's spelling. For the full range check use `NativeAccount::parse_muxed_address`(crate::NativeAccount::parse_muxed_address).

`pub fn is_muxed_id(text: &str) -> bool` · [Source](../../../stellar-colibri/src/validation.rs#L19)

## Function is_network_config

Recognize the network type tag and the presence of a passphrase. Use `NetworkConfig::from_json`(crate::NetworkConfig::from_json) for validation.

`pub fn is_network_config(value: &Value) -> bool` · [Source](../../../stellar-colibri/src/validation.rs#L35)

## Function is_signing_threshold

A signing weight must be an integer that fits in a byte.

`pub fn is_signing_threshold(value: &Value) -> bool` · [Source](../../../stellar-colibri/src/validation.rs#L27)

## Function is_wasm_hash

A lowercase SHA-256 digest in hexadecimal.

`pub fn is_wasm_hash(text: &str) -> bool` · [Source](../../../stellar-colibri/src/validation.rs#L43)

## Import Value

Dynamic JSON input for validation before conversion to typed values. Imported from `serde_json::Value`. [Import](../../../stellar-colibri/src/validation.rs#L10)
