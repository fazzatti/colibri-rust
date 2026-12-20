use super::*;

/// Account threshold category required by a classic operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum OperationThreshold {
    /// Low threshold, also used for transaction-level authorization.
    Low = 1,
    /// Medium threshold, used by ordinary payments.
    Medium = 2,
    /// High threshold, used by sensitive account changes.
    High = 3,
}

/// Address and threshold a source must satisfy for an operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignatureRequirement {
    /// None denotes the transaction source.
    pub address: Option<AccountId>,
    /// Required threshold category. The account’s ledger entry determines the actual
    /// weight.
    pub threshold: OperationThreshold,
}
impl SignatureRequirement {
    /// Resolve an optional G or M source and retain its threshold requirement.
    pub fn from_source(source: Option<&str>, threshold: OperationThreshold) -> Result<Self> {
        source
            .filter(|s| !s.is_empty())
            .map(|address| {
                address
                    .parse::<MuxedAccount>()
                    .map(MuxedAccount::account_id)
            })
            .transpose()
            .map(|address| Self { address, threshold })
            .map_err(|e| AUTH_COT_001.caused_by(e))
    }
}
/// Classification follows the Colibri classic operation policy, including
/// explicitly zeroed weights. Soroban operations have their own authorization.
pub fn classic_threshold(operation: &Operation) -> Option<SignatureRequirement> {
    use OperationBody::*;
    use OperationThreshold::*;
    let threshold = match &operation.body {
        AllowTrust(_) | BumpSequence(_) | SetTrustLineFlags(_) => Low,
        AccountMerge(_) => High,
        SetOptions(op) if changes_thresholds(op) => High,
        Inflation | InvokeHostFunction(_) | ExtendFootprintTtl(_) | RestoreFootprint(_) => {
            return None;
        }
        _ => Medium,
    };
    Some(SignatureRequirement {
        address: operation
            .source_account
            .clone()
            .map(MuxedAccount::account_id),
        threshold,
    })
}
fn changes_thresholds(op: &SetOptionsOp) -> bool {
    [
        op.master_weight,
        op.low_threshold,
        op.med_threshold,
        op.high_threshold,
    ]
    .iter()
    .any(Option::is_some)
        || op.signer.is_some()
}
