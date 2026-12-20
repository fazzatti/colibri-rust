# stellar_colibri::sponsorship

[API reference](../README.md) · [Claimable balances and sponsored reserves](../../guides/claims.md)

Explicit begin/end sponsorship blocks. Nested operation sources remain untouched.

## On this page

**Function** [`wrap_addresses`](#function-wrap_addresses) · [`wrap_sponsorship`](#function-wrap_sponsorship)

## Function wrap_addresses

Accept G/M and G addresses from an untyped boundary.

`pub fn wrap_addresses(sponsor: &str, sponsored: &str, ops: impl IntoIterator<Item = Operation>) -> Result<Vec<Operation>>` · [Source](../../../stellar-colibri/src/sponsorship.rs#L27)

## Function wrap_sponsorship

Surround operations with begin and end reserve sponsorship. Preserve each original operation source.

`pub fn wrap_sponsorship(sponsor: impl Into<MuxedAccount>, sponsored: AccountId, operations: impl IntoIterator<Item = Operation>) -> Vec<Operation>` · [Source](../../../stellar-colibri/src/sponsorship.rs#L6)
