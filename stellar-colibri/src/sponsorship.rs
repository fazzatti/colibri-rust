//! Explicit begin/end sponsorship blocks. Nested operation sources remain untouched.
use crate::{Result, error::codes::*, xdr::*};

/// Surround operations with begin and end reserve sponsorship. Preserve each original
/// operation source.
pub fn wrap_sponsorship(
    sponsor: impl Into<MuxedAccount>,
    sponsored: AccountId,
    operations: impl IntoIterator<Item = Operation>,
) -> Vec<Operation> {
    let begin = Operation {
        source_account: Some(sponsor.into()),
        body: OperationBody::BeginSponsoringFutureReserves(BeginSponsoringFutureReservesOp {
            sponsored_id: sponsored.clone(),
        }),
    };
    let end = Operation {
        source_account: Some(sponsored.into()),
        body: OperationBody::EndSponsoringFutureReserves,
    };
    std::iter::once(begin)
        .chain(operations)
        .chain([end])
        .collect()
}
/// Accept G/M and G addresses from an untyped boundary.
pub fn wrap_addresses(
    sponsor: &str,
    sponsored: &str,
    ops: impl IntoIterator<Item = Operation>,
) -> Result<Vec<Operation>> {
    let sponsor = sponsor
        .parse::<MuxedAccount>()
        .map_err(|e| SPNS_001.caused_by(e))?;
    let sponsored = sponsored.parse().map_err(|e| SPNS_002.caused_by(e))?;
    Ok(wrap_sponsorship(sponsor, sponsored, ops))
}
