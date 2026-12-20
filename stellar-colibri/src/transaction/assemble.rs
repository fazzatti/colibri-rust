use super::*;

/// Inputs for the final Soroban assembly. Start from the original transaction,
/// preserving sources, memo and preconditions. Changed payloads require signing again.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Assembly {
    /// Simulated footprint and resource declaration.
    pub data: Option<SorobanTransactionData>,
    /// Authorization entries to install on the invocation in order.
    pub auth: VecM<SorobanAuthorizationEntry>,
    /// Optional replacement bid. Omit to retain the original inclusion component.
    pub transaction_fee: Option<TransactionFee>,
    /// Absolute resource fee in stroops. Mutually exclusive with `resources`.
    pub resource_fee: Option<u64>,
    /// Per-field budget changes applied to `data` before computing the total fee.
    pub resources: Option<TransactionResources>,
}
impl Assembly {
    /// Replace all authorization entries and enforce the XDR vector bound.
    pub fn with_auth(self, entries: Vec<SorobanAuthorizationEntry>) -> Result<Self> {
        entries
            .try_into()
            .map(|auth| Self { auth, ..self })
            .map_err(Into::into)
    }
    /// Decode simulated Soroban transaction data from base64 XDR.
    pub fn with_xdr(mut self, data: &str) -> Result<Self> {
        self.data = Some(wire::from_base64(data).map_err(|e| ASM_006.caused_by(e))?);
        Ok(self)
    }
    /// Set a decimal integer resource fee in stroops.
    pub fn with_resource_fee(mut self, amount: &str) -> Result<Self> {
        self.resource_fee = Some(fee::parse_stroops(amount, ASM_016, ASM_014)?);
        Ok(self)
    }
    fn resource_data(&self) -> Result<Option<SorobanTransactionData>> {
        match (self.resources, self.resource_fee) {
            (Some(_), Some(_)) => Err(RES_001.error("Use one resource policy")),
            (Some(resources), None) => {
                crate::resources::apply_resource_config(self.data.as_ref(), &resources).map(Some)
            }
            (None, None) => Ok(self.data.clone()),
            (None, Some(amount)) => {
                let mut data = self.data.clone().unwrap_or_default();
                let fee = u32::try_from(amount).map_err(|_| ASM_014.failure())?;
                if i64::from(fee) < data.resource_fee {
                    return Err(ASM_017.failure());
                }
                data.resource_fee = fee.into();
                Ok(Some(data))
            }
        }
    }
    fn final_fee(&self, base: &TransactionEnvelope, resource: i64) -> Result<u32> {
        let inclusion = inclusion_fee(base);
        if inclusion < 0 {
            return Err(ASM_015.failure());
        }
        let resource = u32::try_from(resource).map_err(|_| ASM_016.failure())?;
        if let Some(fee) = self.transaction_fee {
            return fee.total(1, resource, FeeStage::Assemble);
        }
        (inclusion + i128::from(resource))
            .try_into()
            .map_err(|_| ASM_014.failure())
    }
    /// Assemble an unsigned transaction, leaving the input untouched.
    pub fn assemble(&self, base: &TransactionEnvelope) -> Result<TransactionEnvelope> {
        assemble_transaction(base, self)
    }
}
fn invocation(base: &TransactionEnvelope) -> Result<Transaction> {
    let tx = match base {
        TransactionEnvelope::Tx(e) => e.tx.clone(),
        TransactionEnvelope::TxV0(e) => Transaction::from(&e.tx),
        TransactionEnvelope::TxFeeBump(_) => return Err(ASM_002.failure()),
    };
    if !is_smart_contract(base, false) {
        return Err(ASM_002.failure());
    }
    Ok(tx)
}
/// Apply the new authorization, resources and fee to a single host-function invocation
/// and clear previous signatures.
pub fn assemble_transaction(
    base: &TransactionEnvelope,
    settings: &Assembly,
) -> Result<TransactionEnvelope> {
    let mut tx = invocation(base)?;
    let OperationBody::InvokeHostFunction(call) = &mut tx
        .operations
        .iter_mut()
        .next()
        .expect("exactly one operation")
        .body
    else {
        return Err(ASM_003.failure());
    };
    wire::encode(&settings.auth).map_err(|e| ASM_004.caused_by(e))?;
    call.auth = settings.auth.clone();
    let data = settings.resource_data()?;
    tx.fee = settings.final_fee(base, data.as_ref().map_or(0, |data| data.resource_fee))?;
    tx.ext = data.map_or(TransactionExt::V0, TransactionExt::V1);
    let output = TransactionEnvelope::Tx(TransactionV1Envelope {
        tx,
        signatures: Default::default(),
    });
    wire::encode(&output)
        .map(|_| output)
        .map_err(|e| ASM_005.caused_by(e))
}
