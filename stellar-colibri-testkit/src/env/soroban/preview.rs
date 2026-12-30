use super::*;
use host::RecordingInvocationAuthMode as Auth;
use sim::{LedgerEntryDiff, SimulationAdjustmentConfig as Adjust};
use std::rc::Rc;

fn auth(o: &InvokeHostFunctionOp, p: &Value) -> EnvResult<Auth> {
    let upgraded = p["useUpgradedAuth"].as_bool().unwrap_or(false);
    let default = if o.auth.is_empty() {
        "record"
    } else {
        "enforce"
    };
    match p["authMode"].as_str().unwrap_or(default) {
        "enforce" => Ok(Auth::Enforcing(o.auth.to_vec())),
        "record" => Ok(Auth::recording(true, upgraded)),
        "record_allow_nonroot" => Ok(Auth::recording(false, upgraded)),
        _ => Err(invalid("unknown authMode")),
    }
}
fn change(d: &LedgerEntryDiff) -> Option<Value> {
    // A restored key can be removed again within the same invocation.
    let key = d.state_before.as_ref().or(d.state_after.as_ref())?.to_key();
    let kind = match (&d.state_before, &d.state_after) {
        (None, _) => "created",
        (_, None) => "deleted",
        _ => "updated",
    };
    Some(
        json!({"type":kind,"key":b64(&key),"before":d.state_before.as_ref().map(b64),"after":d.state_after.as_ref().map(b64)}),
    )
}
fn response(r: sim::InvokeHostFunctionSimulationResult) -> Value {
    let mut v = json!({"events":r.diagnostic_events.iter().map(b64).collect::<Vec<_>>(),
        "cost":{"cpuInsns":r.simulated_instructions.to_string(),"memBytes":r.simulated_memory.to_string()}});
    match r.invoke_result {
        Ok(ret) => {
            let data = r.transaction_data.expect("successful host simulation");
            v["results"] =
                json!([{"xdr":b64(&ret),"auth":r.auth.iter().map(b64).collect::<Vec<_>>() }]);
            v["stateChanges"] = json!(
                r.modified_entries
                    .iter()
                    .filter_map(change)
                    .collect::<Vec<_>>()
            );
            add_data(&mut v, &data);
        }
        Err(e) => v["error"] = e.to_string().into(),
    }
    v
}
fn add_data(v: &mut Value, d: &SorobanTransactionData) {
    v["transactionData"] = b64(d).into();
    v["minResourceFee"] = d.resource_fee.to_string().into();
}
impl State {
    // The host draws authorization nonces from this seed. Repeating an identical
    // preview must be deterministic, but a later transaction needs fresh nonces.
    fn simulation_seed(&self, tx: &Transaction) -> [u8; 32] {
        let mut seed = Sha256::new();
        seed.update(self.cfg.seed);
        seed.update(self.network_id());
        seed.update(self.book.seq().to_be_bytes());
        seed.update(bytes(tx));
        seed.finalize().into()
    }

    pub fn simulate(&self, env: &TransactionEnvelope, params: &Value) -> EnvResult<Value> {
        let tx = tx::inner(env).tx;
        require(
            tx.operations.len() == 1 && tx.memo == Memo::None,
            "simulation needs one Soroban operation without a memo",
        )?;
        let op = &tx.operations[0];
        let net = self.book.settings();
        let info = self.book.info(self.network_id(), &net);
        let mut config = Adjust::default_adjustment();
        if let Some(leeway) = params["resourceConfig"]["instructionLeeway"].as_u64() {
            config.instructions =
                sim::SimulationAdjustmentFactor::new(1.0, leeway.try_into().map_err(invalid)?);
        }
        let mut v = if let OperationBody::InvokeHostFunction(o) = &op.body {
            let r = sim::simulate_invoke_host_function_op(
                Rc::new(self.book.clone()),
                &net,
                &config,
                &info,
                o.host_function.clone(),
                auth(o, params)?,
                &tx::source(op, &tx),
                self.simulation_seed(&tx),
                true,
            )
            .map_err(invalid)?;
            response(r)
        } else {
            self.preview_ttl(&tx, &info, &net, &config)?
        };
        v["latestLedger"] = self.book.seq().into();
        Ok(v)
    }
    fn preview_ttl(
        &self,
        tx: &Transaction,
        info: &LedgerInfo,
        net: &NetworkConfig,
        adj: &Adjust,
    ) -> EnvResult<Value> {
        let TransactionExt::V1(d) = &tx.ext else {
            return Err(invalid("expected Soroban footprint"));
        };
        let f = &d.resources.footprint;
        let data = match &tx.operations[0].body {
            OperationBody::RestoreFootprint(_) => {
                sim::simulate_restore_op(&self.book, net, adj, info, &f.read_write)
                    .map(|v| v.transaction_data)
            }
            OperationBody::ExtendFootprintTtl(o) => {
                require(
                    o.extend_to < net.max_entry_ttl
                        && info.sequence_number.checked_add(o.extend_to).is_some(),
                    "extendTo exceeds network TTL",
                )?;
                sim::simulate_extend_ttl_op(&self.book, net, adj, info, &f.read_only, o.extend_to)
                    .map(|v| v.transaction_data)
            }
            _ => return Err(invalid("classic operations cannot be simulated")),
        };
        let mut v = json!({});
        match data {
            Ok(d) => add_data(&mut v, &d),
            Err(e) => v["error"] = e.to_string().into(),
        }
        Ok(v)
    }
}
