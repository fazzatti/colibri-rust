use super::*;
use crate::values::{Parsed, integer, parse_scval};
use serde::Serialize;

/// Operation-level evidence extracted from a failed transaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OperationFailure {
    /// Zero-based position in the operation list.
    pub index: usize,
    /// Operation type if its inner result was available.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
    /// Stable operation result name.
    pub code: String,
}

/// Resource budget and any counters actually present in diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedResourceUsage {
    /// Quantity declared in the transaction.
    pub declared: u32,
    /// Observed count in decimal, when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used: Option<String>,
    /// Positive excess above the declared amount, when observed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exceeded_by: Option<String>,
}
impl FailedResourceUsage {
    fn new(declared: u32) -> Self {
        Self {
            declared,
            used: None,
            exceeded_by: None,
        }
    }
    fn observe(&mut self, data: &ScVal) {
        if matches!(data, ScVal::I32(_) | ScVal::U32(_)) {
            return;
        }
        if let Some(n) = integer(data).filter(|n| n.sign() != num_bigint::Sign::Minus) {
            self.used = Some(n.to_string());
            self.exceeded_by = Some((n - self.declared).max(0.into()).to_string());
        }
    }
}
/// Budgets and measured use for the failed contract transaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedResources {
    /// CPU instruction counts.
    pub instructions: FailedResourceUsage,
    /// Disk reads in bytes.
    pub disk_read_bytes: FailedResourceUsage,
    /// Writes in bytes.
    pub write_bytes: FailedResourceUsage,
}

impl FailedResources {
    fn declared(tx: &TransactionEnvelope) -> Option<Self> {
        let ext = match tx {
            TransactionEnvelope::Tx(tx) => &tx.tx.ext,
            TransactionEnvelope::TxV0(_) => return None,
            TransactionEnvelope::TxFeeBump(bump) => &inner(bump).tx.ext,
        };
        let TransactionExt::V1(data) = ext else {
            return None;
        };
        Some(Self {
            instructions: FailedResourceUsage::new(data.resources.instructions),
            disk_read_bytes: FailedResourceUsage::new(data.resources.disk_read_bytes),
            write_bytes: FailedResourceUsage::new(data.resources.write_bytes),
        })
    }
    fn observe(&mut self, event: &ContractEvent) {
        if event.type_ != ContractEventType::Diagnostic || event.contract_id.is_some() {
            return;
        }
        let ContractEventBody::V0(body) = &event.body;
        let [group, metric] = body.topics.as_slice() else {
            return;
        };
        if parse_scval(group) != Parsed::Text("core_metrics".into()) {
            return;
        }
        let Parsed::Text(name) = parse_scval(metric) else {
            return;
        };
        match name.as_str() {
            "cpu_insn" => self.instructions.observe(&body.data),
            "ledger_read_byte" => self.disk_read_bytes.observe(&body.data),
            "ledger_write_byte" => self.write_bytes.observe(&body.data),
            _ => {}
        }
    }
}
/// Declared bids and any actual charges visible in the failure evidence, in stroops.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionFailureFees {
    /// Full fee bid including any resource component.
    pub declared_total_fee: String,
    /// Resource component of the bid.
    pub declared_resource_fee: String,
    /// Fee bid remaining after subtracting the resource component.
    pub declared_inclusion_fee: String,
    /// Total fee reported by the ledger.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charged_fee: Option<String>,
    /// Nonrefundable charge from Soroban metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub non_refundable_fee_charged: Option<String>,
    /// Actual refundable fee component from Soroban metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refundable_fee_charged: Option<String>,
    /// Rent component of the charge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rent_fee_charged: Option<String>,
}
fn components(meta: &TransactionMeta) -> Option<&SorobanTransactionMetaExtV1> {
    let ext = match meta {
        TransactionMeta::V3(m) => &m.soroban_meta.as_ref()?.ext,
        TransactionMeta::V4(m) => &m.soroban_meta.as_ref()?.ext,
        _ => return None,
    };
    match ext {
        SorobanTransactionMetaExt::V0 => None,
        SorobanTransactionMetaExt::V1(d) => Some(d),
    }
}
/// Failure summary retaining outer and inner results separately.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionFailure {
    /// Outermost transaction result code, if available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_code: Option<String>,
    /// Inner result code when a fee bump exposes one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inner_transaction_code: Option<String>,
    /// Operation details when the protocol provided an operation list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operations: Option<Vec<OperationFailure>>,
    /// Resource usage for envelopes carrying a Soroban resource budget.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources: Option<FailedResources>,
    /// Fee evidence, including bids even if charges are unavailable.
    pub fees: TransactionFailureFees,
}

pub(crate) fn camel_case(name: &str) -> String {
    let mut name = name.to_owned();
    name[..1].make_ascii_lowercase();
    name
}

// The generated XDR unions expose no shared result-code accessor. Match
// exhaustively so a protocol update introducing an operation fails at compile time.
pub(crate) fn operation_result_name(op: &OperationResultTr) -> &'static str {
    macro_rules! dispatch{
        ($($arm:ident),+)=>{match op{$(OperationResultTr::$arm(r)=>r.name()),+}};
    }
    dispatch!(
        CreateAccount,
        Payment,
        PathPaymentStrictReceive,
        ManageSellOffer,
        CreatePassiveSellOffer,
        SetOptions,
        ChangeTrust,
        AllowTrust,
        AccountMerge,
        Inflation,
        ManageData,
        BumpSequence,
        ManageBuyOffer,
        PathPaymentStrictSend,
        CreateClaimableBalance,
        ClaimClaimableBalance,
        BeginSponsoringFutureReserves,
        EndSponsoringFutureReserves,
        RevokeSponsorship,
        Clawback,
        ClawbackClaimableBalance,
        SetTrustLineFlags,
        LiquidityPoolDeposit,
        LiquidityPoolWithdraw,
        InvokeHostFunction,
        ExtendFootprintTtl,
        RestoreFootprint
    )
}
pub(crate) fn operation_code(op: &OperationResultTr) -> String {
    let prefix = match op {
        OperationResultTr::CreatePassiveSellOffer(_) => "ManageSellOffer",
        _ => op.name(),
    };
    format!("{}{}", camel_case(prefix), operation_result_name(op))
}
fn operation((index, result): (usize, &OperationResult)) -> OperationFailure {
    match result {
        OperationResult::OpInner(tr) => OperationFailure {
            index,
            operation: Some(camel_case(tr.name())),
            code: operation_code(tr),
        },
        _ => OperationFailure {
            index,
            operation: None,
            code: camel_case(result.name()),
        },
    }
}
fn results(result: &TransactionResult) -> (Option<String>, Option<&[OperationResult]>) {
    use TransactionResultResult::*;
    match &result.result {
        TxSuccess(ops) | TxFailed(ops) => (None, Some(ops)),
        TxFeeBumpInnerFailed(pair) | TxFeeBumpInnerSuccess(pair) => {
            let r = &pair.result.result;
            let ops = match r {
                InnerTransactionResultResult::TxFailed(ops)
                | InnerTransactionResultResult::TxSuccess(ops) => Some(ops.as_slice()),
                _ => None,
            };
            (Some(camel_case(r.name())), ops)
        }
        _ => (None, None),
    }
}

/// Return the outer transaction result name in the portable error-list shape.
pub fn parse_error_result(result: Option<&TransactionResult>) -> Option<Vec<String>> {
    result.map(|r| vec![camel_case(r.result.name())])
}
/// Report observed counters only when the ledger supplied core diagnostics.
/// No deficits are inferred from an operation error code.
pub fn parse_transaction_failure(
    tx: &TransactionEnvelope,
    result: Option<&TransactionResult>,
    meta: Option<&TransactionMeta>,
    diagnostics: &[DiagnosticEvent],
) -> TransactionFailure {
    let charged = meta.and_then(components);
    let (inner_transaction_code, ops) = result.map(results).unwrap_or_default();
    let mut resources = FailedResources::declared(tx);
    if let Some(r) = &mut resources {
        for diagnostic in diagnostics {
            r.observe(&diagnostic.event)
        }
    }
    TransactionFailure {
        transaction_code: result.map(|r| camel_case(r.result.name())),
        inner_transaction_code,
        operations: ops.map(|ops| ops.iter().enumerate().map(operation).collect()),
        resources,
        fees: TransactionFailureFees {
            declared_total_fee: total_fee(tx).to_string(),
            declared_resource_fee: resource_fee(tx).to_string(),
            declared_inclusion_fee: inclusion_fee(tx).to_string(),
            charged_fee: result.map(|r| r.fee_charged.to_string()),
            non_refundable_fee_charged: charged
                .map(|m| m.total_non_refundable_resource_fee_charged.to_string()),
            refundable_fee_charged: charged
                .map(|m| m.total_refundable_resource_fee_charged.to_string()),
            rent_fee_charged: charged.map(|m| m.rent_fee_charged.to_string()),
        },
    }
}
/// Parse decoded RPC results from a third-party XDR adapter. Native envelopes
/// should use [`parse_error_result`] to avoid the intermediate JSON.
pub fn parse_error_result_json(raw: &serde_json::Value) -> Result<Option<Vec<String>>> {
    if raw.is_null() {
        return Ok(None);
    }
    let result = &raw["result"];
    if let Some(tag) = result["type"].as_str() {
        return Ok(Some(vec![tag.into()]));
    }
    let invalid =
        || crate::wire::diagnostics::transaction_result(raw["xdr"].as_str().unwrap_or_default());
    let operations = result["results"].as_array().ok_or_else(invalid)?;
    operations
        .iter()
        .map(|item| item.as_str().map(str::to_owned).ok_or_else(invalid))
        .collect::<Result<Vec<_>>>()
        .map(Some)
}
