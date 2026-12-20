use super::*;
use crate::{rpc, transaction::Assembly, wire};
use serde::Deserialize;
use serde_json::Value;

/// Authorization behavior requested from the simulation host.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthMode {
    /// Discover the authorization entries required by the invocation.
    Record,
    /// Record authorization including calls outside the root invocation.
    RecordAllowNonroot,
    /// Check supplied credentials during execution.
    Enforce,
}
/// Controls sent with the RPC simulation request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SimulationOptions {
    /// Explicit mode or `None` to let RPC select it from the envelope.
    pub auth_mode: Option<AuthMode>,
    /// Requested extra instruction allowance.
    pub instruction_leeway: Option<u32>,
    /// Ask for upgraded authorization formats. Enabled by default.
    pub use_upgraded_auth: bool,
}
impl Default for SimulationOptions {
    fn default() -> Self {
        Self {
            auth_mode: None,
            instruction_leeway: None,
            use_upgraded_auth: true,
        }
    }
}
/// Host function result from a simulation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimulationResult {
    /// Authorization entries returned by the simulation.
    pub auth: Vec<SorobanAuthorizationEntry>,
    /// Returned Soroban value, including explicit void.
    pub retval: ScVal,
}
/// Predicted ledger change from a simulation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimulationStateChange {
    /// Server’s change kind.
    pub kind: String,
    /// Affected ledger key.
    pub key: LedgerKey,
    /// Entry before execution, absent for a creation.
    pub before: Option<LedgerEntry>,
    /// Predicted entry after execution, absent for a deletion.
    pub after: Option<LedgerEntry>,
}
/// Restore information returned for archived ledger entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestorePreamble {
    /// Minimum resource charge in stroops for the restoration.
    pub min_resource_fee: u64,
    /// Footprint and resources for restoring the archived entries.
    pub transaction_data: SorobanTransactionData,
}
/// Successful simulation containing predicted resources, return data and protocol
/// evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Simulation {
    /// Latest ledger observed by the simulator.
    pub latest_ledger: u32,
    /// Soroban footprint and budget for assembly.
    pub transaction_data: SorobanTransactionData,
    /// Minimum resource fee quoted by RPC, in stroops.
    pub min_resource_fee: u64,
    /// Decoded host diagnostics.
    pub events: Vec<DiagnosticEvent>,
    /// Invocation result when the operation returns one.
    pub result: Option<SimulationResult>,
    /// Restoration data, if required before the invocation can proceed.
    pub restore_preamble: Option<RestorePreamble>,
    /// Predicted ledger modifications in server order.
    pub state_changes: Vec<SimulationStateChange>,
    /// Original simulation result for replay and inspection.
    pub raw: Value,
}
impl Simulation {
    /// Whether RPC supplied a restoration preamble.
    pub fn needs_restore(&self) -> bool {
        self.restore_preamble.is_some()
    }
    /// Borrow the simulated result without taking ownership of the other evidence.
    pub fn return_value(&self) -> Option<&ScVal> {
        self.result.as_ref().map(|r| &r.retval)
    }
    /// Borrow the recorded authorizations, empty if there was no invocation result.
    pub fn auth(&self) -> &[SorobanAuthorizationEntry] {
        self.result.as_ref().map_or(&[], |r| &r.auth)
    }
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Response {
    latest_ledger: u32,
    transaction_data: String,
    min_resource_fee: String,
    events: Option<Vec<String>>,
    results: Option<Vec<Row>>,
    restore_preamble: Option<Restore>,
    state_changes: Option<Vec<Change>>,
}
#[derive(Deserialize)]
struct Row {
    auth: Option<Vec<String>>,
    xdr: Option<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Restore {
    min_resource_fee: Option<String>,
    transaction_data: String,
}
#[derive(Deserialize)]
struct Change {
    #[serde(rename = "type")]
    kind: String,
    key: String,
    before: Option<String>,
    after: Option<String>,
}

fn fee(text: &str) -> Result<u64> {
    text.parse().map_err(|e| SIM_003.caused_by(e))
}
fn optional<T: ReadXdr>(value: Option<String>) -> Result<Option<T>> {
    value
        .filter(|v| !v.is_empty())
        .map(wire::from_base64)
        .transpose()
}
fn many<T: ReadXdr>(values: Option<Vec<String>>) -> Result<Vec<T>> {
    values
        .unwrap_or_default()
        .into_iter()
        .map(wire::from_base64)
        .collect()
}
fn parse_result(row: Row) -> Result<SimulationResult> {
    Ok(SimulationResult {
        auth: many(row.auth)?,
        retval: optional(row.xdr)?.unwrap_or(ScVal::Void),
    })
}
fn restore(input: Restore) -> Result<RestorePreamble> {
    Ok(RestorePreamble {
        min_resource_fee: fee(input.min_resource_fee.as_deref().unwrap_or_default())?,
        transaction_data: wire::from_base64(input.transaction_data)?,
    })
}
fn change(c: Change) -> Result<SimulationStateChange> {
    Ok(SimulationStateChange {
        kind: c.kind,
        key: wire::from_base64(c.key)?,
        before: optional(c.before)?,
        after: optional(c.after)?,
    })
}
fn success(raw: Value) -> Result<Simulation> {
    let response: Response = rpc::decode(raw.clone())?;
    let mut results = response.results.unwrap_or_default();
    if results.len() > 1 {
        return Err(SIM_003.error("Expected at most one simulation result"));
    }
    let result = results.pop().map(parse_result).transpose()?;
    let restore_preamble = response
        .restore_preamble
        .filter(|v| !v.transaction_data.is_empty())
        .map(restore)
        .transpose()?;
    let state_changes = response
        .state_changes
        .unwrap_or_default()
        .into_iter()
        .map(change)
        .collect::<Result<_>>()?;
    Ok(Simulation {
        latest_ledger: response.latest_ledger,
        min_resource_fee: fee(&response.min_resource_fee)?,
        transaction_data: wire::from_base64(response.transaction_data)?,
        events: many(response.events)?,
        result,
        restore_preamble,
        state_changes,
        raw,
    })
}
/// Decode a recorded simulation or return the structured failure with the
/// original RPC response retained. No restoration is submitted implicitly.
pub fn parse_simulation(raw: Value) -> Result<Simulation> {
    if raw["error"].is_string() {
        return Err(parse_failed_simulation(raw).into_error());
    }
    success(raw).map_err(|e| {
        if e.is(SIM_003) {
            e
        } else {
            SIM_003.caused_by(e)
        }
    })
}
impl RpcClient {
    /// Simulate a single candidate with explicit authorization and resource settings.
    pub async fn simulate(
        &self,
        tx: &TransactionEnvelope,
        options: SimulationOptions,
    ) -> Result<Simulation> {
        let encoded = wire::base64(tx).map_err(|e| SIM_002.caused_by(e))?;
        let mut params = json!({"transaction":encoded,"useUpgradedAuth":options.use_upgraded_auth});
        if let Some(mode) = options.auth_mode {
            params["authMode"] = json!(mode);
        }
        if let Some(leeway) = options.instruction_leeway {
            params["resourceConfig"] = json!({"instructionLeeway":leeway});
        }
        let raw = self
            .request("simulateTransaction", params)
            .await
            .map_err(|e| SIM_002.caused_by(e))?;
        parse_simulation(raw)
    }
}
/// Simulate with upgraded authorization enabled and the server’s default mode.
pub async fn simulate_transaction(tx: &TransactionEnvelope, rpc: &RpcClient) -> Result<Simulation> {
    rpc.simulate(tx, SimulationOptions::default()).await
}
/// Use the recording data to prepare a delegated operation for enforcement.
/// Ordinary credentials bypass this assembly. Padding is reserved for the final pass.
pub fn assemble_for_enforcement(
    base: &TransactionEnvelope,
    authorized: &Operation,
    recording: &Assembly,
) -> Result<TransactionEnvelope> {
    if !auth::operation_has_delegated_authorization(authorized) {
        return Ok(base.clone());
    }
    let auth = authorized.auths().cloned().collect();
    Assembly {
        resources: None,
        ..recording.clone()
    }
    .with_auth(auth)
    .and_then(|a| a.assemble(base))
}
/// Re-simulate an envelope with delegated authorization. Reuse the recording for ordinary
/// entries.
pub async fn enforce_simulation(
    tx: &TransactionEnvelope,
    recording: Simulation,
    rpc: &RpcClient,
) -> Result<Simulation> {
    if tx::operations(tx)
        .iter()
        .any(auth::operation_has_delegated_authorization)
    {
        simulate_transaction(tx, rpc).await
    } else {
        Ok(recording)
    }
}
