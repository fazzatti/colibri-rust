# stellar_colibri::claimable_balance

[API reference](../README.md) · [Claimable balances and sponsored reserves](../../guides/claims.md)

Ledger-close time predicates and claimable balance operations.

## On this page

**Function** [`all_of`](#function-all_of) · [`and`](#function-and) · [`any_of`](#function-any_of) · [`at_or_after`](#function-at_or_after) · [`before`](#function-before) · [`before_absolute_time`](#function-before_absolute_time) · [`before_relative_time`](#function-before_relative_time) · [`between`](#function-between) · [`claim`](#function-claim) · [`claimant`](#function-claimant) · [`decode_predicate`](#function-decode_predicate) · [`ledger_seconds`](#function-ledger_seconds) · [`not`](#function-not) · [`or`](#function-or) · [`parse_predicate_seconds`](#function-parse_predicate_seconds) · [`unconditional`](#function-unconditional) · [`validate_predicate`](#function-validate_predicate)

## Function all_of

Combine a nonempty slice as a balanced conjunction and check its final depth.

`pub fn all_of(predicates: &[ClaimPredicate]) -> Result<ClaimPredicate>` · [Source](../../../stellar-colibri/src/claimable_balance.rs#L123)

## Function and

Require both predicates, accounting for the extra nesting level.

`pub fn and(a: ClaimPredicate, b: ClaimPredicate) -> Result<ClaimPredicate>` · [Source](../../../stellar-colibri/src/claimable_balance.rs#L100)

## Function any_of

Combine a nonempty slice as a balanced disjunction and check its final depth.

`pub fn any_of(predicates: &[ClaimPredicate]) -> Result<ClaimPredicate>` · [Source](../../../stellar-colibri/src/claimable_balance.rs#L127)

## Function at_or_after

Allow the first ledger closing at or after the requested instant.

`pub fn at_or_after(start: SystemTime) -> Result<ClaimPredicate>` · [Source](../../../stellar-colibri/src/claimable_balance.rs#L47)

## Function before

Require a ledger close before this instant, including fractional-second boundaries.

`pub fn before(date: SystemTime) -> Result<ClaimPredicate>` · [Source](../../../stellar-colibri/src/claimable_balance.rs#L40)

## Function before_absolute_time

Require a close time strictly before the supplied Unix second.

`pub fn before_absolute_time(value: impl ToString) -> Result<ClaimPredicate>` · [Source](../../../stellar-colibri/src/claimable_balance.rs#L20)

## Function before_relative_time

Require a close time strictly before the given interval from balance creation expires.

`pub fn before_relative_time(value: impl ToString) -> Result<ClaimPredicate>` · [Source](../../../stellar-colibri/src/claimable_balance.rs#L24)

## Function between

Require a close in `[start, end)`. Reject intervals containing no whole ledger second.

`pub fn between(start: SystemTime, end: SystemTime) -> Result<ClaimPredicate>` · [Source](../../../stellar-colibri/src/claimable_balance.rs#L51)

## Function claim

Build a claim operation with an explicit source account.

`pub fn claim(balance_id: ClaimableBalanceId, source: impl Into<MuxedAccount>) -> Operation` · [Source](../../../stellar-colibri/src/claimable_balance.rs#L140)

## Function claimant

Pair a destination with a validated predicate for balance creation.

`pub fn claimant(destination: AccountId, predicate: ClaimPredicate) -> Result<Claimant>` · [Source](../../../stellar-colibri/src/claimable_balance.rs#L131)

## Function decode_predicate

Decode bounded binary XDR and validate the resulting predicate tree.

`pub fn decode_predicate(bytes: &[u8]) -> Result<ClaimPredicate>` · [Source](../../../stellar-colibri/src/claimable_balance.rs#L90)

## Function ledger_seconds

First ledger-close second at or after an elapsed time since the Unix epoch.

`pub fn ledger_seconds(delta: Duration) -> Result<i64>` · [Source](../../../stellar-colibri/src/claimable_balance.rs#L34)

## Function not

Invert a predicate if the resulting tree fits the protocol depth limit.

`pub fn not(child: ClaimPredicate) -> Result<ClaimPredicate>` · [Source](../../../stellar-colibri/src/claimable_balance.rs#L108)

## Function or

Accept either child, accounting for the extra nesting level.

`pub fn or(a: ClaimPredicate, b: ClaimPredicate) -> Result<ClaimPredicate>` · [Source](../../../stellar-colibri/src/claimable_balance.rs#L104)

## Function parse_predicate_seconds

Parse a digits-only, nonnegative second count representable by XDR.

`pub fn parse_predicate_seconds(text: &str) -> Option<i64>` · [Source](../../../stellar-colibri/src/claimable_balance.rs#L6)

## Function unconditional

Allow the claimant to claim at any ledger close.

`pub fn unconditional() -> ClaimPredicate` · [Source](../../../stellar-colibri/src/claimable_balance.rs#L16)

## Function validate_predicate

Check a maximum of four levels, logical arities, present children and nonnegative times.

`pub fn validate_predicate(predicate: &ClaimPredicate) -> Result<()>` · [Source](../../../stellar-colibri/src/claimable_balance.rs#L86)
