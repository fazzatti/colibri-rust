//! Explicit Soroban limits and network-priced resource padding.
//!
//! [`TransactionResources::apply`] changes only the requested dimensions.
//! [`calculate_resource_padding`] also prices those changes and produces a
//! configuration to apply once, after the last simulation.
use crate::{
    ColibriError, LedgerEntries, Result, RpcClient, error::codes::*, kernel, ledger::keys, wire,
    xdr::*,
};
use num_bigint::BigUint;
use num_traits::ToPrimitive;
use serde_json::{Value, json};

mod config;
mod quote;
mod settings;
pub use quote::*;
pub use settings::*;

/// Extra units requested relative to a simulation’s recommended value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Adjustment {
    /// A fixed number of units in the field’s native scale.
    Amount(u64),
    /// A decimal percentage. For example 0.5 means half a percent.
    Percent(f64),
}
impl Default for Adjustment {
    fn default() -> Self {
        Self::Amount(0)
    }
}
/// Policy for one field of a Soroban resource declaration.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ResourceChange {
    /// Use the simulation’s value unchanged.
    #[default]
    Keep,
    /// Choose an absolute value at least as large as the recommendation.
    Override(u64),
    /// Add a fixed or percentage amount to the recommendation.
    Pad(Adjustment),
}

/// Independent resource adjustments. Unspecified fields retain the simulated budget.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransactionResources {
    /// Change the CPU instruction allowance.
    pub instructions: ResourceChange,
    /// Change the disk read budget in bytes.
    pub disk_read_bytes: ResourceChange,
    /// Change the ledger write budget in bytes.
    pub write_bytes: ResourceChange,
    /// Change the resource fee bid in stroops.
    pub resource_fee: ResourceChange,
}
fn below(name: &str, configured: u64, recommended: u64) -> ColibriError {
    RES_002.data(json!({"resource":name,"configured":configured.to_string(),"recommended":recommended.to_string()}))
}
fn overflow(name: &str, requested: impl ToString, maximum: u64) -> ColibriError {
    RES_003.data(
        json!({"resource":name,"requested":requested.to_string(),"maximum":maximum.to_string()}),
    )
}
fn invalid(field: &str, value: impl serde::Serialize) -> ColibriError {
    RES_001.data(json!({"field":field,"value":value}))
}
fn percentage(base: u32, pct: f64, field: &str) -> Result<u64> {
    if !pct.is_finite() || pct < 0.0 {
        return Err(invalid(field, pct));
    }
    // LowerExp is the shortest round-trippable decimal. Integer arithmetic
    // keeps 0.0000001% and values at an exact storage boundary precise.
    let repr = format!("{:e}", pct.abs());
    let (mantissa, exponent) = repr.split_once('e').expect("formatted scientific notation");
    let decimals = mantissa.split_once('.').map_or(0, |(_, f)| f.len() as i32);
    let scale = decimals + 2 - exponent.parse::<i32>().expect("finite exponent");
    let numerator = mantissa
        .replace('.', "")
        .parse::<BigUint>()
        .expect("decimal mantissa")
        * base;
    let factor = BigUint::from(10u8).pow(scale.unsigned_abs());
    let amount = if scale < 0 {
        numerator * factor
    } else {
        (numerator + &factor - 1u8) / factor
    };
    amount
        .to_u64()
        .ok_or_else(|| overflow(field, amount, u32::MAX.into()))
}
impl Adjustment {
    /// Convert to added units, rounding a percentage up to a whole unit.
    pub fn amount(self, base: u32, field: &str) -> Result<u64> {
        match self {
            Self::Amount(value) => Ok(value),
            Self::Percent(pct) => percentage(base, pct, field),
        }
    }
}
impl ResourceChange {
    /// Apply the change, enforcing the recommendation as a floor and the XDR width as a
    /// ceiling.
    pub fn resolve(self, base: u32, field: &str) -> Result<u32> {
        let (amount, absolute) = match self {
            Self::Keep => return Ok(base),
            Self::Override(v) => (v, true),
            Self::Pad(v) => (v.amount(base, field)?, false),
        };
        kernel::resource_value(base, amount, absolute).map_err(|err| match err {
            kernel::ResourceError::Below => below(field, amount, u64::from(base)),
            kernel::ResourceError::Overflow => {
                let requested = u128::from(amount) + if absolute { 0 } else { u128::from(base) };
                overflow(field, requested, u32::MAX.into())
            }
        })
    }
}
impl TransactionResources {
    /// Apply to a copy, preserving footprint, archived indexes and the input.
    pub fn apply(&self, data: &SorobanTransactionData) -> Result<SorobanTransactionData> {
        let mut adjusted = data.clone();
        let r = &mut adjusted.resources;
        r.instructions = self.instructions.resolve(r.instructions, "instructions")?;
        r.disk_read_bytes = self
            .disk_read_bytes
            .resolve(r.disk_read_bytes, "diskReadBytes")?;
        r.write_bytes = self.write_bytes.resolve(r.write_bytes, "writeBytes")?;
        let base = checked_fee(data.resource_fee)?;
        adjusted.resource_fee = self.resource_fee.resolve(base, "resourceFee")?.into();
        Ok(adjusted)
    }
}
fn checked_fee(fee: i64) -> Result<u32> {
    if fee < 0 {
        return Err(invalid("simulation.resourceFee", fee.to_string()));
    }
    fee.try_into()
        .map_err(|_| overflow("resourceFee", fee, u32::MAX.into()))
}
/// Require simulation data and return an adjusted copy for assembly.
pub fn apply_resource_config(
    data: Option<&SorobanTransactionData>,
    config: &TransactionResources,
) -> Result<SorobanTransactionData> {
    data.ok_or_else(|| RES_004.failure())
        .and_then(|data| config.apply(data))
}
