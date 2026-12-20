# stellar_colibri::helpers

[API reference](../README.md) · [Accounts, addresses and muxed recipients](../../guides/accounts.md)

Common input validation and protocol derivations.

## On this page

**Struct** [`BoundedArray`](#struct-boundedarray)

**Function** [`asset_contract_id`](#function-asset_contract_id) · [`calculate_contract_id`](#function-calculate_contract_id) · [`derive_contract_id`](#function-derive_contract_id) · [`drop_non_printable`](#function-drop_non_printable) · [`generate_random_salt`](#function-generate_random_salt) · [`is_bounded`](#function-is_bounded) · [`is_non_blank`](#function-is_non_blank) · [`is_truthy`](#function-is_truthy) · [`non_blank`](#function-non_blank) · [`normalize_binary_data`](#function-normalize_binary_data) · [`require`](#function-require) · [`validate_array`](#function-validate_array)

## Function asset_contract_id

Derive the Stellar Asset Contract ID for an asset on the selected network.

`pub fn asset_contract_id(passphrase: &str, asset: &Asset) -> Result<ContractId>` · [Source](../../../stellar-colibri/src/helpers.rs#L36)

## Struct BoundedArray

A variable-size array whose length is validated once. Its mutable view can replace elements but cannot violate the length invariant.

`pub struct BoundedArray<T, const MIN: usize, const MAX: usize>(/* private fields */);` · [Source](../../../stellar-colibri/src/helpers.rs#L100)

| Method | Behavior |
| --- | --- |
| [`pub fn into_inner(self) -> Vec<T>`](../../../stellar-colibri/src/helpers.rs#L121) | Release the checked vector without copying its elements. |

**Conversions and other implementations**

- [`impl<T, const MIN: usize, const MAX: usize> Deref for BoundedArray<T, MIN, MAX>`](../../../stellar-colibri/src/helpers.rs#L125)
- [`impl<T, const MIN: usize, const MAX: usize> DerefMut for BoundedArray<T, MIN, MAX>`](../../../stellar-colibri/src/helpers.rs#L131)
- [`impl<T, const MIN: usize, const MAX: usize> TryFrom<Vec<T>> for BoundedArray<T, MIN, MAX>`](../../../stellar-colibri/src/helpers.rs#L102)

## Function calculate_contract_id

Derive a contract ID from the network, deploying address and salt.

`pub fn calculate_contract_id(passphrase: &str, source: &ScAddress, salt: [u8; 32]) -> Result<ContractId>` · [Source](../../../stellar-colibri/src/helpers.rs#L22)

## Function derive_contract_id

Derive the ID using the canonical network-bound XDR preimage.

`pub fn derive_contract_id(passphrase: &str, preimage: ContractIdPreimage) -> Result<ContractId>` · [Source](../../../stellar-colibri/src/helpers.rs#L14)

## Function drop_non_printable

Keep printable ASCII characters, including spaces.

`pub fn drop_non_printable(value: &str) -> String` · [Source](../../../stellar-colibri/src/helpers.rs#L45)

## Function generate_random_salt

A new independent salt for a contract deployment.

`pub fn generate_random_salt() -> [u8; 32]` · [Source](../../../stellar-colibri/src/helpers.rs#L7)

## Function is_bounded

Whether the slice length is in the inclusive range.

`pub fn is_bounded<T>(items: &[T], min: usize, max: usize) -> bool` · [Source](../../../stellar-colibri/src/helpers.rs#L83)

## Function is_non_blank

Whether the JSON value is a string containing a non-whitespace character.

`pub fn is_non_blank(value: &Value) -> bool` · [Source](../../../stellar-colibri/src/helpers.rs#L79)

## Function is_truthy

Loose external input validation, for example wallet or API JSON.

`pub fn is_truthy(value: &Value) -> bool` · [Source](../../../stellar-colibri/src/helpers.rs#L69)

## Function non_blank

Reject whitespace-only input and otherwise preserve the original string.

`pub fn non_blank<'a>(value: &'a str, subject: &str) -> Result<&'a str>` · [Source](../../../stellar-colibri/src/helpers.rs#L49)

## Function normalize_binary_data

Copy a binary view to an owned, contiguous vector.

`pub fn normalize_binary_data(bytes: impl AsRef<[u8]>) -> Vec<u8> ⓘ` · [Source](../../../stellar-colibri/src/helpers.rs#L41)

## Function require

Convert a failed precondition to `HLP_BOOL_00` with the supplied subject.

`pub fn require(check: bool, subject: &str) -> Result<()>` · [Source](../../../stellar-colibri/src/helpers.rs#L59)

## Function validate_array

Validate untyped array and bound inputs before accepting decoded configuration.

`pub fn validate_array(value: &Value, min: &Value, max: &Value) -> Result<()>` · [Source](../../../stellar-colibri/src/helpers.rs#L88)
