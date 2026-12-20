use super::*;
use serde_json::{Value, json};
/// Minimum base bid in stroops per operation accepted by the builder.
pub const MINIMUM_BASE_FEE: u64 = 100;
/// Maximum ordinary transaction fee representable in XDR.
pub const MAXIMUM_TRANSACTION_FEE: u32 = u32::MAX;

/// Context that determines whether fee validation returns builder or assembly errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeeStage {
    /// Initial transaction construction.
    Build,
    /// Final Soroban transaction assembly.
    Assemble,
}
impl FeeStage {
    pub(super) fn code(self, build: ErrorCode, assemble: ErrorCode) -> ErrorCode {
        match self {
            Self::Build => build,
            Self::Assemble => assemble,
        }
    }
    fn amount_error(self, mode: &str) -> ErrorCode {
        match mode {
            "base" => self.code(BTX_001, ASM_008),
            "inclusion" => self.code(BTX_013, ASM_009),
            _ => self.code(BTX_014, ASM_010),
        }
    }
}
fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}
pub(super) fn parse_stroops(text: &str, invalid: ErrorCode, overflow: ErrorCode) -> Result<u64> {
    if !digits(text) {
        return Err(invalid.failure());
    }
    text.parse().map_err(|_| overflow.failure())
}
impl TransactionFee {
    /// Parse a single legacy quoted base bid or an explicit fee object.
    pub fn from_inputs(base: Option<&str>, fee: Option<&Value>) -> Result<Self> {
        match (base, fee) {
            (Some(text), None) => {
                if text.starts_with('-') && digits(&text[1..]) {
                    return Err(BTX_002.failure());
                }
                parse_stroops(text, BTX_001, BTX_017).map(Self::Base)
            }
            (None, Some(value)) => Self::from_json(value, FeeStage::Build),
            _ => Err(BTX_012.failure()),
        }
    }
    /// Decode exactly one of `base`, `inclusion` or `max` as a decimal string of stroops.
    pub fn from_json(value: &Value, stage: FeeStage) -> Result<Self> {
        let bad = stage.code(BTX_012, ASM_007);
        let o = value
            .as_object()
            .filter(|o| o.len() == 1)
            .ok_or_else(|| bad.failure())?;
        let (name, value) = o.iter().next().expect("exactly one fee mode");
        let constructor = match name.as_str() {
            "base" => Self::Base as fn(u64) -> Self,
            "inclusion" => Self::Inclusion,
            "max" => Self::Max,
            _ => return Err(bad.failure()),
        };
        let invalid = stage.amount_error(name);
        let text = value.as_str().ok_or_else(|| invalid.failure())?;
        parse_stroops(text, invalid, stage.code(BTX_017, ASM_014)).map(constructor)
    }
    /// Compute the checked total for an operation count and resource component,
    /// respecting the minimum inclusion bid.
    pub fn total(self, count: u32, resources: u32, stage: FeeStage) -> Result<u32> {
        kernel::fee_total(self,count,resources).map_err(|err|{
            use kernel::FeeError::*;
            let code=match err{
                Base=>stage.code(BTX_002,ASM_011),
                Inclusion=>stage.code(BTX_015,ASM_012),
                Max=>stage.code(BTX_016,ASM_013),
                Overflow=>stage.code(BTX_017,ASM_014),
            };
            code.data(json!({"operations":count,"resourceFee":resources.to_string(),"minimumInclusionFee":(100*u64::from(count)).to_string()}))
        })
    }
}

fn bump_inner(tx: &TransactionEnvelope) -> Result<TransactionV1Envelope> {
    match tx {
        TransactionEnvelope::Tx(v) => Ok(v.clone()),
        TransactionEnvelope::TxV0(v) if v.tx.time_bounds.is_some() => Ok(TransactionV1Envelope {
            tx: Transaction::from(&v.tx),
            signatures: v.signatures.clone(),
        }),
        TransactionEnvelope::TxV0(_) => {
            Err(WFB_004.error("A legacy inner transaction needs time bounds"))
        }
        TransactionEnvelope::TxFeeBump(_) => Err(WFB_002.failure()),
    }
}
/// Preserve the signed inner envelope and account for the outer operation
/// while charging the inner Soroban resources exactly once.
pub fn wrap_fee_bump(
    tx: &TransactionEnvelope,
    fee_source: impl Into<MuxedAccount>,
    base: u64,
) -> Result<TransactionEnvelope> {
    bump(tx, fee_source.into(), base)
}
fn bump(
    tx: &TransactionEnvelope,
    fee_source: MuxedAccount,
    base: u64,
) -> Result<TransactionEnvelope> {
    let inner = bump_inner(tx)?;
    let count = inner.tx.operations.len() as i128;
    let base = i128::from(base);
    if base < 100 || base * count < inclusion_fee(tx) {
        return Err(WFB_005.failure());
    }
    let resources = resource_fee(tx);
    if resources < 0 {
        return Err(WFB_004.failure());
    }
    let fee = (base * (count + 1) + i128::from(resources))
        .try_into()
        .map_err(|_| WFB_004.failure())?;
    Ok(TransactionEnvelope::TxFeeBump(FeeBumpTransactionEnvelope {
        tx: FeeBumpTransaction {
            fee_source,
            fee,
            inner_tx: FeeBumpTransactionInnerTx::Tx(inner),
            ext: FeeBumpTransactionExt::V0,
        },
        signatures: Default::default(),
    }))
}
/// Parse a decimal or scientific-notation base bid whose value is an exact
/// number of stroops. No floating-point conversion is performed.
pub fn wrap_fee_bump_decimal(
    tx: &TransactionEnvelope,
    fee_source: MuxedAccount,
    bid: &str,
) -> Result<TransactionEnvelope> {
    use num_traits::ToPrimitive;
    let scaled = crate::from_decimals(bid, 32).map_err(|e| WFB_004.caused_by(e))?;
    let unit = crate::amount::BigInt::from(10u32).pow(32);
    if &scaled % &unit != 0.into() {
        return Err(WFB_004.error("The fee must be an integral number of stroops"));
    }
    let amount = (scaled / unit).to_u64().ok_or_else(|| WFB_005.failure())?;
    bump(tx, fee_source, amount)
}
