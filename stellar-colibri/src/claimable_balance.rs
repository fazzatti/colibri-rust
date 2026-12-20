//! Ledger-close time predicates and claimable balance operations.
use crate::{ErrorCode, Result, error::codes::*, xdr::*};
use std::time::{SystemTime, UNIX_EPOCH};

/// Parse a digits-only, nonnegative second count representable by XDR.
pub fn parse_predicate_seconds(text: &str) -> Option<i64> {
    text.bytes()
        .all(|c| c.is_ascii_digit())
        .then(|| text.parse::<i64>().ok())
        .flatten()
}
fn seconds(value: impl ToString, code: ErrorCode) -> Result<i64> {
    parse_predicate_seconds(&value.to_string()).ok_or_else(|| code.failure())
}
/// Allow the claimant to claim at any ledger close.
pub fn unconditional() -> ClaimPredicate {
    ClaimPredicate::Unconditional
}
/// Require a close time strictly before the supplied Unix second.
pub fn before_absolute_time(value: impl ToString) -> Result<ClaimPredicate> {
    seconds(value, CBPR_002).map(ClaimPredicate::BeforeAbsoluteTime)
}
/// Require a close time strictly before the given interval from balance creation expires.
pub fn before_relative_time(value: impl ToString) -> Result<ClaimPredicate> {
    seconds(value, CBPR_003).map(ClaimPredicate::BeforeRelativeTime)
}
fn ledger_time(date: SystemTime) -> Result<i64> {
    let delta = date
        .duration_since(UNIX_EPOCH)
        .map_err(|e| CBPR_001.caused_by(e))?;
    ledger_seconds(delta)
}
/// First ledger-close second at or after an elapsed time since the Unix epoch.
pub fn ledger_seconds(delta: std::time::Duration) -> Result<i64> {
    // Ledger closes occur at whole seconds. Compare a strict upper bound
    // against the first whole second at or after this instant.
    i64::try_from(delta.as_nanos().div_ceil(1_000_000_000)).map_err(|e| CBPR_001.caused_by(e))
}
/// Require a ledger close before this instant, including fractional-second boundaries.
pub fn before(date: SystemTime) -> Result<ClaimPredicate> {
    ledger_time(date).map(ClaimPredicate::BeforeAbsoluteTime)
}
fn invert(child: ClaimPredicate) -> ClaimPredicate {
    ClaimPredicate::Not(Some(Box::new(child)))
}
/// Allow the first ledger closing at or after the requested instant.
pub fn at_or_after(start: SystemTime) -> Result<ClaimPredicate> {
    before(start).map(invert)
}
/// Require a close in `[start, end)`. Reject intervals containing no whole ledger second.
pub fn between(start: SystemTime, end: SystemTime) -> Result<ClaimPredicate> {
    let start = ledger_time(start)?;
    let end = ledger_time(end)?;
    if start >= end {
        return Err(CBPR_013.failure());
    }
    and(
        invert(ClaimPredicate::BeforeAbsoluteTime(start)),
        ClaimPredicate::BeforeAbsoluteTime(end),
    )
}
fn validate_children(children: &[ClaimPredicate], depth: u8, code: ErrorCode) -> Result<()> {
    if children.len() != 2 {
        return Err(code.failure());
    }
    children
        .iter()
        .try_for_each(|child| validate(child, depth + 1))
}
fn validate(predicate: &ClaimPredicate, depth: u8) -> Result<()> {
    if depth > 4 {
        return Err(CBPR_005.failure());
    }
    match predicate {
        ClaimPredicate::And(children) => validate_children(children, depth, CBPR_006),
        ClaimPredicate::Or(children) => validate_children(children, depth, CBPR_007),
        ClaimPredicate::Not(None) => Err(CBPR_008.failure()),
        ClaimPredicate::Not(Some(child)) => validate(child, depth + 1),
        ClaimPredicate::BeforeAbsoluteTime(t) if *t < 0 => Err(CBPR_009.failure()),
        ClaimPredicate::BeforeRelativeTime(t) if *t < 0 => Err(CBPR_010.failure()),
        _ => Ok(()),
    }
}
/// Check a maximum of four levels, logical arities, present children and nonnegative
/// times.
pub fn validate_predicate(predicate: &ClaimPredicate) -> Result<()> {
    validate(predicate, 1)
}
/// Decode bounded binary XDR and validate the resulting predicate tree.
pub fn decode_predicate(bytes: &[u8]) -> Result<ClaimPredicate> {
    let p = crate::wire::decode(bytes).map_err(|e| CBPR_004.caused_by(e))?;
    validate_predicate(&p).map(|()| p)
}
fn pair(a: ClaimPredicate, b: ClaimPredicate) -> Result<VecM<ClaimPredicate, 2>> {
    validate(&a, 2)?;
    validate(&b, 2)?;
    Ok(vec![a, b].try_into().expect("two elements"))
}
/// Require both predicates, accounting for the extra nesting level.
pub fn and(a: ClaimPredicate, b: ClaimPredicate) -> Result<ClaimPredicate> {
    pair(a, b).map(ClaimPredicate::And)
}
/// Accept either child, accounting for the extra nesting level.
pub fn or(a: ClaimPredicate, b: ClaimPredicate) -> Result<ClaimPredicate> {
    pair(a, b).map(ClaimPredicate::Or)
}
/// Invert a predicate if the resulting tree fits the protocol depth limit.
pub fn not(child: ClaimPredicate) -> Result<ClaimPredicate> {
    validate(&child, 2).map(|()| invert(child))
}
type Combine = fn(ClaimPredicate, ClaimPredicate) -> Result<ClaimPredicate>;
fn combine(nodes: &[ClaimPredicate], join: Combine, empty: ErrorCode) -> Result<ClaimPredicate> {
    match nodes {
        [] => Err(empty.failure()),
        [only] => validate_predicate(only).map(|()| only.clone()),
        _ => {
            let (left, right) = nodes.split_at(nodes.len() / 2);
            join(combine(left, join, empty)?, combine(right, join, empty)?)
        }
    }
}
/// Combine a nonempty slice as a balanced conjunction and check its final depth.
pub fn all_of(predicates: &[ClaimPredicate]) -> Result<ClaimPredicate> {
    combine(predicates, and, CBPR_011)
}
/// Combine a nonempty slice as a balanced disjunction and check its final depth.
pub fn any_of(predicates: &[ClaimPredicate]) -> Result<ClaimPredicate> {
    combine(predicates, or, CBPR_012)
}
/// Pair a destination with a validated predicate for balance creation.
pub fn claimant(destination: AccountId, predicate: ClaimPredicate) -> Result<Claimant> {
    validate_predicate(&predicate).map(|()| {
        Claimant::ClaimantTypeV0(ClaimantV0 {
            destination,
            predicate,
        })
    })
}
/// Build a claim operation with an explicit source account.
pub fn claim(balance_id: ClaimableBalanceId, source: impl Into<MuxedAccount>) -> Operation {
    Operation {
        source_account: Some(source.into()),
        body: OperationBody::ClaimClaimableBalance(ClaimClaimableBalanceOp { balance_id }),
    }
}
