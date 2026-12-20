use super::*;
use ResourceChange::Pad;
use std::num::NonZeroU64;

/// Extra resources to price against the network settings.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ResourcePaddingRequest {
    /// Additional instruction budget.
    pub instructions: Adjustment,
    /// Additional disk reads in bytes.
    pub disk_read_bytes: Adjustment,
    /// Additional writes in bytes.
    pub write_bytes: Adjustment,
    /// Extra refundable allowance. Percentages apply to the original resource fee.
    pub refundable_fee: Adjustment,
}
/// Additional fees in stroops, relative to the original simulation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeeBreakdown {
    /// Incremental charges for metered resources after rounding.
    pub non_refundable_fee: u64,
    /// Requested extra refundable amount.
    pub refundable_fee: u64,
    /// Total amount to add to the simulated fee.
    pub resource_fee: u64,
}
/// Priced adjustments with enough provenance to compare against later simulations.
#[derive(Debug, Clone, PartialEq)]
pub struct ResourcePaddingCalculation {
    /// Resolved additions ready for transaction assembly.
    pub padding: TransactionResources,
    /// Additional fee components, in stroops.
    pub breakdown: FeeBreakdown,
    /// Original transaction data as base64 XDR.
    pub simulation_data_xdr: String,
    /// Ledger used for the simulation.
    pub simulation_ledger: u32,
    /// Ledger at which the fee settings were observed.
    pub settings_ledger: u32,
    /// Protocol version for the pricing rules.
    pub protocol_version: u32,
    /// Network identity used for this quote.
    pub network_passphrase: String,
}
#[derive(Default)]
struct Meter {
    before: u64,
    added: u64,
}
impl Meter {
    fn include(
        &mut self,
        field: &str,
        before: u32,
        after: u32,
        limit: u64,
        rate: u64,
        increment: NonZeroU64,
    ) -> Result<()> {
        if u64::from(after) > limit {
            return Err(overflow(field, after, limit));
        }
        if rate > i64::MAX as u64 {
            return Err(overflow(field, rate, i64::MAX as u64));
        }
        let original = kernel::metered_fee(before, rate, increment);
        self.before += original;
        self.added += kernel::metered_fee(after, rate, increment) - original;
        Ok(())
    }
}
fn price(
    original: &SorobanResources,
    adjusted: &SorobanResources,
    settings: &NetworkResourceSettings,
) -> Result<Meter> {
    let limits = settings.limits;
    let rates = settings.fees;
    let mut meter = Meter::default();
    let instruction = NonZeroU64::new(10_000).expect("nonzero constant");
    let kb = NonZeroU64::new(1024).expect("nonzero constant");
    meter.include(
        "instructions",
        original.instructions,
        adjusted.instructions,
        limits.instructions,
        rates.per_instruction_increment,
        instruction,
    )?;
    meter.include(
        "diskReadBytes",
        original.disk_read_bytes,
        adjusted.disk_read_bytes,
        limits.disk_read_bytes.into(),
        rates.per_disk_read_kb,
        kb,
    )?;
    meter.include(
        "writeBytes",
        original.write_bytes,
        adjusted.write_bytes,
        limits.write_bytes.into(),
        rates.per_write_kb,
        kb,
    )?;
    Ok(meter)
}
fn breakdown(meter: Meter, fee: u32, extra: Adjustment) -> Result<FeeBreakdown> {
    if meter.before > u64::from(fee) {
        return Err(below("simulation.resourceFee", fee.into(), meter.before));
    }
    let refundable_fee = extra.amount(fee, "refundableFee")?;
    let total = meter.added.saturating_add(refundable_fee);
    Pad(Adjustment::Amount(total)).resolve(fee, "resourceFee")?;
    Ok(FeeBreakdown {
        non_refundable_fee: meter.added,
        refundable_fee,
        resource_fee: total,
    })
}
fn extra(original: u32, adjusted: u32) -> ResourceChange {
    Pad(Adjustment::Amount(u64::from(adjusted - original)))
}
/// Quote differences of rounded totals. Percentage-based refundable padding
/// is measured against the original resource fee and charged exactly once.
pub fn calculate_resource_padding(
    data: Option<&SorobanTransactionData>,
    simulation_ledger: u32,
    settings: &NetworkResourceSettings,
    request: ResourcePaddingRequest,
) -> Result<ResourcePaddingCalculation> {
    let original = data.ok_or_else(|| RES_004.failure())?;
    let adjusted = TransactionResources {
        instructions: Pad(request.instructions),
        disk_read_bytes: Pad(request.disk_read_bytes),
        write_bytes: Pad(request.write_bytes),
        resource_fee: ResourceChange::Keep,
    }
    .apply(original)?;
    let before = &original.resources;
    let after = &adjusted.resources;
    let meter = price(before, after, settings)?;
    let fee = adjusted.resource_fee as u32; // Checked by TransactionResources::apply.
    let breakdown = breakdown(meter, fee, request.refundable_fee)?;
    let padding = TransactionResources {
        instructions: extra(before.instructions, after.instructions),
        disk_read_bytes: extra(before.disk_read_bytes, after.disk_read_bytes),
        write_bytes: extra(before.write_bytes, after.write_bytes),
        resource_fee: Pad(Adjustment::Amount(breakdown.resource_fee)),
    };
    Ok(ResourcePaddingCalculation {
        padding,
        breakdown,
        simulation_data_xdr: wire::base64(original)?,
        simulation_ledger,
        settings_ledger: settings.latest_ledger,
        protocol_version: settings.protocol_version,
        network_passphrase: settings.network_passphrase.clone(),
    })
}
