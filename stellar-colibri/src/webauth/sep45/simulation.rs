use super::*;
use crate::{
    ContractCall,
    processes::{AuthMode, Simulation, SimulationOptions},
    strkey::account_id,
};

/// Evidence from simulating a signed challenge without submitting the simulated
/// transaction.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Sep45SimulationReceipt {
    /// Ledger reported by RPC for this simulation.
    pub latest_ledger: u32,
    /// Encoded simulation-only transaction.
    pub transaction_xdr: String,
    /// Keys read by the verification call.
    pub read_only_footprint: Vec<String>,
    /// Keys writable by the verification call after checking the permitted nonce
    /// footprint.
    pub read_write_footprint: Vec<String>,
}

fn validate_write(key: &LedgerKey, allowed: &[ScAddress], contract: &ContractId) -> Result<()> {
    let LedgerKey::ContractData(data) = key else {
        return Err(SEP45_SIM_UNSAFE_FOOTPRINT.data(json!({"ledgerKeyType":key.name()})));
    };
    let code = match &data.key {
        ScVal::LedgerKeyNonce(_) if allowed.contains(&data.contract) => return Ok(()),
        ScVal::LedgerKeyContractInstance
            if data.contract == ScAddress::Contract(contract.clone()) =>
        {
            return Ok(());
        }
        ScVal::LedgerKeyContractInstance => SEP45_SIM_INVALID_RESTORATION,
        _ => SEP45_SIM_UNSAFE_FOOTPRINT,
    };
    Err(code.data(json!({"address":data.contract.to_string(),"keyType":data.key.name()})))
}
/// Only role nonces and restoration of the web-auth instance can be written.
pub fn validate_sep45_footprint(
    writes: &[LedgerKey],
    allowed_nonce_addresses: &[ScAddress],
    web_auth_contract_id: &ContractId,
) -> Result<()> {
    writes
        .iter()
        .try_for_each(|key| validate_write(key, allowed_nonce_addresses, web_auth_contract_id))
}
fn check_footprints(simulation: &Simulation, verified: &VerifiedSep45Challenge) -> Result<()> {
    let mut addresses = vec![
        ScAddress::Contract(verified.account.clone()),
        ScAddress::Account(verified.server.server_account.clone()),
    ];
    addresses.extend(
        verified
            .client_domain_account
            .clone()
            .map(ScAddress::Account),
    );
    let validate = |data: &SorobanTransactionData| {
        validate_sep45_footprint(
            &data.resources.footprint.read_write,
            &addresses,
            &verified.web_auth_contract_id,
        )
    };
    validate(&simulation.transaction_data)?;
    if let Some(restore) = &simulation.restore_preamble {
        validate(&restore.transaction_data)?;
    }
    Ok(())
}
/// Build the zero-sequence simulation envelope. It is never signed or broadcast.
pub fn sep45_simulation_transaction(
    contract: ContractId,
    argument: ScVal,
    entries: AuthorizationEntries,
) -> TransactionEnvelope {
    // Preserve the server's precise argument bytes, including its map order.
    let call = ContractCall {
        contract_id: contract,
        function: ScSymbol(METHOD.try_into().expect("fixed short symbol")),
        args: vec![argument].try_into().expect("single argument"),
        auth: entries,
        source: None,
    };
    let tx = Transaction {
        source_account: account_id([0; 32]).into(),
        fee: 100,
        seq_num: SequenceNumber(0),
        cond: Preconditions::Time(TimeBounds::default()),
        operations: vec![call.operation()]
            .try_into()
            .expect("single web_auth_verify operation"),
        ..Default::default()
    };
    TransactionEnvelope::Tx(TransactionV1Envelope {
        tx,
        signatures: Default::default(),
    })
}
fn simulation_failure(cause: ColibriError) -> ColibriError {
    if cause.is(SIM_002) {
        SEP45_SIM_RPC_FAILED.caused_by(cause)
    } else {
        SEP45_SIM_ENFORCEMENT_FAILED.caused_by(cause)
    }
}
fn receipt(tx: &TransactionEnvelope, simulation: &Simulation) -> Result<Sep45SimulationReceipt> {
    let footprint = &simulation.transaction_data.resources.footprint;
    let encode = |keys: &[LedgerKey]| keys.iter().map(wire::base64).collect::<Result<Vec<_>>>();
    wire::base64(tx).and_then(|transaction_xdr| {
        encode(&footprint.read_only).and_then(|read_only_footprint| {
            encode(&footprint.read_write).map(|read_write_footprint| Sep45SimulationReceipt {
                transaction_xdr,
                latest_ledger: simulation.latest_ledger,
                read_only_footprint,
                read_write_footprint,
            })
        })
    })
}
pub(super) async fn latest(rpc: &RpcClient) -> Result<u32> {
    rpc.latest_ledger()
        .await
        .map(|ledger| ledger.sequence)
        .map_err(|e| SEP45_SIM_RPC_FAILED.caused_by(e))
}
/// Check validity, run in enforcement mode and reject unexpected writes or restoration
/// footprints.
pub async fn simulate_sep45_challenge(
    challenge: &Sep45AuthorizedChallenge,
    rpc: &RpcClient,
) -> Result<Sep45SimulationReceipt> {
    let current = latest(rpc).await?;
    if current >= challenge.until {
        return Err(SEP45_AUTH_EXPIRED
            .data(json!({"latestLedger":current,"validUntilLedgerSeq":challenge.until})));
    }
    let verified = challenge.verified();
    let tx = sep45_simulation_transaction(
        verified.web_auth_contract_id.clone(),
        verified.invocation_argument.clone(),
        challenge.entries().clone(),
    );
    let options = SimulationOptions {
        auth_mode: Some(AuthMode::Enforce),
        use_upgraded_auth: false,
        ..Default::default()
    };
    let result = rpc
        .simulate(&tx, options)
        .await
        .map_err(simulation_failure)?;
    check_footprints(&result, verified)?;
    receipt(&tx, &result)
}
