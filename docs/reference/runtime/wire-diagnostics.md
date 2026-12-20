# stellar_colibri::wire::diagnostics

[API reference](../README.md) · [XDR, validation and diagnostic data](../../guides/encoding.md)

Typed diagnostics for adapters that read untyped XDR data. These constructors also work for RPC and wallet libraries using a different XDR representation. Include only public data when creating diagnostic metadata.

## On this page

**Enum** [`AuthField`](#enum-authfield)

**Function** [`asset`](#function-asset) · [`change_trust_asset`](#function-change_trust_asset) · [`conversion`](#function-conversion) · [`invalid`](#function-invalid) · [`invalid_signer`](#function-invalid_signer) · [`muxed_account`](#function-muxed_account) · [`transaction_result`](#function-transaction_result) · [`trustline_asset`](#function-trustline_asset) · [`unknown_value`](#function-unknown_value) · [`unsupported_value`](#function-unsupported_value)

## Function asset

Report an unsupported asset discriminant.

`pub fn asset(kind: &str) -> ColibriError` · [Source](../../../stellar-colibri/src/wire/diagnostics.rs#L12)

## Enum AuthField

A discriminator for which part of an external authorization entry failed.

`pub enum AuthField` · [Source](../../../stellar-colibri/src/wire/diagnostics.rs#L65)

| Variant and payload | Behavior |
| --- | --- |
| [`AddressType`](../../../stellar-colibri/src/wire/diagnostics.rs#L67) | Decoding the authorization entry to retrieve the address discriminant failed. |
| [`Signer`](../../../stellar-colibri/src/wire/diagnostics.rs#L69) | Decoding the authorization entry to retrieve the signer failed. |
| [`SignerCredentials`](../../../stellar-colibri/src/wire/diagnostics.rs#L71) | Reading the signer’s credentials failed. |
| [`MissingSignerCredentials`](../../../stellar-colibri/src/wire/diagnostics.rs#L73) | Signer lookup requires address credentials. |
| [`AddressTypeCredentials`](../../../stellar-colibri/src/wire/diagnostics.rs#L75) | Reading credentials to identify the address type failed. |
| [`MissingAddressTypeCredentials`](../../../stellar-colibri/src/wire/diagnostics.rs#L77) | Address type lookup requires address credentials. |

| Method | Behavior |
| --- | --- |
| [`pub fn error(self, entry: &str) -> ColibriError`](../../../stellar-colibri/src/wire/diagnostics.rs#L81) | Construct a diagnostic containing the encoded authorization entry. |

## Function change_trust_asset

Report an unsupported change-trust asset variant.

`pub fn change_trust_asset(kind: &str) -> ColibriError` · [Source](../../../stellar-colibri/src/wire/diagnostics.rs#L21)

## Function conversion

Identify which input failed conversion to the requested protocol type.

`pub fn conversion(input: &str, ty: &str) -> ColibriError` · [Source](../../../stellar-colibri/src/wire/diagnostics.rs#L55)

## Function invalid

Describe malformed XDR with a caller-provided reason.

`pub fn invalid(reason: &str) -> ColibriError` · [Source](../../../stellar-colibri/src/wire/diagnostics.rs#L48)

## Function invalid_signer

Describe a decoded address that cannot act as an authorization signer.

`pub fn invalid_signer(entry: &str, signer: &str) -> ColibriError` · [Source](../../../stellar-colibri/src/wire/diagnostics.rs#L120)

## Function muxed_account

Report a muxed-account discriminant that cannot be converted.

`pub fn muxed_account(kind: &str) -> ColibriError` · [Source](../../../stellar-colibri/src/wire/diagnostics.rs#L39)

## Function transaction_result

Record the encoded transaction result that failed to decode.

`pub fn transaction_result(raw: &str) -> ColibriError` · [Source](../../../stellar-colibri/src/wire/diagnostics.rs#L129)

## Function trustline_asset

Report an unsupported ledger trustline asset variant.

`pub fn trustline_asset(kind: &str) -> ColibriError` · [Source](../../../stellar-colibri/src/wire/diagnostics.rs#L30)

## Function unknown_value

Identify a Soroban value discriminant the decoder does not recognize.

`pub fn unknown_value(kind: &str) -> ColibriError` · [Source](../../../stellar-colibri/src/wire/diagnostics.rs#L145)

## Function unsupported_value

Identify a known Soroban value unsupported by the requested conversion.

`pub fn unsupported_value(kind: &str) -> ColibriError` · [Source](../../../stellar-colibri/src/wire/diagnostics.rs#L138)
