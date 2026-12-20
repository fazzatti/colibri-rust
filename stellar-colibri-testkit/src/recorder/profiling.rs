use super::*;
use serde_json::Value;
use stellar_colibri::{
    error::codes::STX_010,
    processes::{FailedSubmission, Simulation, Submission},
    signer::transaction_hash,
    transaction as tx, wire,
    xdr::*,
};

pub(super) fn camel(value: &str) -> String {
    let mut name = value.to_owned();
    name[..1].make_ascii_lowercase();
    name
}
impl OperationEvidence {
    /// Describe a host function without retaining contract code or signatures.
    pub fn from_operation(operation: &Operation) -> Self {
        let mut detail = Self {
            kind: camel(operation.body.name()),
            ..Self::default()
        };
        match &operation.body {
            OperationBody::InvokeHostFunction(op) => {
                detail.host_function = Some(format!("hostFunctionType{}", op.host_function.name()));
                if let HostFunction::InvokeContract(call) = &op.host_function {
                    detail.contract = Some(call.contract_address.to_string());
                    detail.method = Some(call.function_name.to_string());
                }
            }
            OperationBody::ExtendFootprintTtl(op) => detail.extend_to = Some(op.extend_to),
            _ => {}
        }
        detail
    }
}
impl ExecutionEvidence {
    /// Record native operation kinds and available invocation details in transaction
    /// order.
    pub fn operations(&mut self, ops: &[Operation]) {
        let details: Vec<_> = ops.iter().map(OperationEvidence::from_operation).collect();
        self.operations = details.iter().map(|d| d.kind.clone()).collect();
        let last = details.iter().rfind(|d| d.method.is_some());
        self.method = last.and_then(|d| d.method.clone());
        self.contract = last.and_then(|d| d.contract.clone());
        self.operation_details = Some(details);
    }
}
fn resource_budget(r: &SorobanResources) -> Value {
    json!({"instructions":r.instructions,"diskReadBytes":r.disk_read_bytes,"writeBytes":r.write_bytes,
        "footprint":{"readOnly":r.footprint.read_only,"readWrite":r.footprint.read_write}})
}
fn budget(tx: &TransactionEnvelope) -> Option<&SorobanResources> {
    let ext = match tx {
        TransactionEnvelope::TxV0(_) => return None,
        TransactionEnvelope::Tx(e) => &e.tx.ext,
        TransactionEnvelope::TxFeeBump(e) => &tx::inner(e).tx.ext,
    };
    match ext {
        TransactionExt::V1(data) => Some(&data.resources),
        TransactionExt::V0 => None,
    }
}
fn fees(meta: &TransactionMeta) -> Option<Value> {
    let ext = match meta {
        TransactionMeta::V3(m) => &m.soroban_meta.as_ref()?.ext,
        TransactionMeta::V4(m) => &m.soroban_meta.as_ref()?.ext,
        _ => return None,
    };
    let SorobanTransactionMetaExt::V1(fees) = ext else {
        return None;
    };
    Some(
        json!({"totalNonRefundableResourceFeeCharged":fees.total_non_refundable_resource_fee_charged.to_string(),
        "totalRefundableResourceFeeCharged":fees.total_refundable_resource_fee_charged.to_string(),
        "rentFeeCharged":fees.rent_fee_charged.to_string()}),
    )
}

impl ExecutionRecorder {
    /// Record budgets independently of whether a restoration preamble is present.
    pub fn simulation(&self, sim: &Simulation, stage: &str) -> ResourceProfile {
        let mut profile = ResourceProfile {
            stage: stage.into(),
            ..Default::default()
        };
        if sim.raw["events"].is_array() || !sim.events.is_empty() {
            profile.events = self.simulation_events(&sim.events);
        }
        if sim.raw["stateChanges"].is_array() || !sim.state_changes.is_empty() {
            profile.ledger_changes = self.simulation_changes(&sim.state_changes);
        }
        let flags = self.options().profiling;
        if flags.resources {
            let resources = &sim.transaction_data.resources;
            profile.instructions = Some(resources.instructions);
            profile.disk_read_bytes = Some(resources.disk_read_bytes);
            profile.write_bytes = Some(resources.write_bytes);
            profile.read_only_entries = Some(resources.footprint.read_only.len());
            profile.read_write_entries = Some(resources.footprint.read_write.len());
        }
        if flags.fees {
            profile.min_resource_fee = Some(sim.min_resource_fee.to_string());
        }
        if let Some(restore) = &sim.restore_preamble {
            let mut data = serde_json::Map::new();
            if flags.fees {
                data.insert(
                    "minResourceFee".into(),
                    restore.min_resource_fee.to_string().into(),
                );
            }
            if flags.resources {
                data.insert(
                    "resources".into(),
                    resource_budget(&restore.transaction_data.resources),
                );
            }
            if !data.is_empty() {
                profile.restoration = self.safe(&Value::Object(data));
            }
        }
        profile
    }
    /// Snapshot authorization entries according to the configured detail and signature
    /// policy.
    pub fn authorization(&self, entries: &[SorobanAuthorizationEntry]) -> Option<Value> {
        let kind = |entry: &SorobanAuthorizationEntry| {
            format!("sorobanCredentials{}", entry.credentials.name())
        };
        let n = self.options().limits.entries;
        match self.options().authorization.level {
            Detail::None => None,
            Detail::Summary => {
                let types = entries.iter().take(n).map(kind).collect::<Vec<_>>();
                self.safe(&json!({"entries": entries.len(), "types": types}))
            }
            Detail::Full => {
                let data = entries
                    .iter()
                    .take(n)
                    .map(|entry| self.entry(entry, kind(entry)))
                    .collect();
                self.safe(&Value::Array(data))
            }
        }
    }
    fn entry(&self, entry: &SorobanAuthorizationEntry, kind: String) -> Value {
        let mut data = json!({"type":kind});
        let bytes = match wire::encode(entry) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.diagnostic(format!(
                    "Authorization entry encoding failed. {}",
                    error.code
                ));
                return data;
            }
        };
        data["invocation"] = json!(entry.root_invocation);
        let address = match &entry.credentials {
            SorobanCredentials::SourceAccount => None,
            SorobanCredentials::Address(c) | SorobanCredentials::AddressV2(c) => Some(c),
            SorobanCredentials::AddressWithDelegates(c) => Some(&c.address_credentials),
        };
        if let Some(c) = address {
            data["address"] = c.address.to_string().into();
            data["nonce"] = c.nonce.to_string().into();
            data["expiresAtLedger"] = c.signature_expiration_ledger.into();
        }
        if self.options().authorization.signatures {
            // Use the validated bytes and avoid serializing the credentials again.
            data["encodedEntry"] =
                base64::Engine::encode(&base64::engine::general_purpose::STANDARD, bytes).into();
        }
        data
    }
    /// Keep transaction identities and costs, never store envelope signatures.
    pub fn submitted(
        &self,
        tx: &TransactionEnvelope,
        passphrase: &str,
        exec: &mut ExecutionEvidence,
    ) {
        exec.chain = ChainStatus::Unknown;
        exec.hash = transaction_hash(tx, passphrase).ok().map(hex::encode);
        exec.inner_hash = if let TransactionEnvelope::TxFeeBump(bump) = tx {
            transaction_hash(
                &TransactionEnvelope::Tx(tx::inner(bump).clone()),
                passphrase,
            )
            .ok()
            .map(hex::encode)
        } else {
            None
        };
        exec.operations(tx::operations(tx));
        let mut submitted = json!({"source":tx::source(tx).to_string()});
        match wire::encode(tx) {
            Ok(bytes) => submitted["envelopeBytes"] = bytes.len().into(),
            Err(e) => self.diagnostic(format!("Envelope encoding failed. {}", e.code)),
        }
        if self.options().profiling.fees {
            submitted["maxFee"] = tx::total_fee(tx).to_string().into();
        }
        if self.options().profiling.resources
            && let Some(r) = budget(tx)
        {
            submitted["resourceBudget"] = resource_budget(r);
        }
        exec.submitted = self.safe(&submitted);
    }
    /// Enrich an existing execution with its confirmed transaction, fees, events and
    /// ledger observations.
    pub fn confirmed(&self, value: &Submission, exec: &mut ExecutionEvidence) {
        exec.hash = Some(value.hash.clone());
        exec.chain = ChainStatus::ConfirmedSuccess;
        self.outcome(
            Some(&value.response.result_xdr),
            Some(&value.response.result_meta_xdr),
            exec,
        );
    }
    /// Only terminal RPC failures demonstrate on-chain failure.
    pub fn failed(&self, error: &ColibriError, exec: &mut ExecutionEvidence) {
        if !error.is(STX_010) {
            return;
        }
        exec.chain = ChainStatus::ConfirmedFailed;
        if let Some(value) = FailedSubmission::from_error(error) {
            exec.hash = Some(value.hash.clone());
            self.outcome(value.result.as_ref(), value.result_meta.as_ref(), exec);
        } else {
            let data = error.data().unwrap_or(&Value::Null);
            let result = data["resultXDR"]
                .as_str()
                .and_then(|s| wire::from_base64(s).ok());
            let meta = data["resultMetaXDR"]
                .as_str()
                .and_then(|s| wire::from_base64(s).ok());
            self.outcome(result.as_ref(), meta.as_ref(), exec);
        }
    }
    fn outcome(
        &self,
        result: Option<&TransactionResult>,
        meta: Option<&TransactionMeta>,
        exec: &mut ExecutionEvidence,
    ) {
        if self.options().profiling.fees {
            exec.fee_charged = result.map(|r| r.fee_charged.to_string());
            exec.resource_fees = meta.and_then(fees).and_then(|v| self.safe(&v));
        }
        if let Some(meta) = meta {
            exec.events = self.confirmed_events(meta);
            exec.ledger_changes = self.confirmed_changes(meta);
        }
    }
}
