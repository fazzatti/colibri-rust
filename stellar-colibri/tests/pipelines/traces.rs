//! Verify Convee process hooks and RPC trace ordering.
//! JS getAccount is one JSON-RPC getLedgerEntries call on the wire.
use super::*;
use std::sync::{Arc, Mutex};
use stellar_colibri::{ContractCall, ledger::keys};
use support::{account, batch};

fn reference(name: &str) -> Value {
    let mut data: Value = serde_json::from_str(include_str!("pipelines.json")).unwrap();
    data[name].take()
}
fn source() -> Value {
    batch([account(signer().public_key(), 31)])
}
fn call() -> ContractCall {
    ContractCall::new(ContractId(Hash([2; 32])), "increment", vec![ScVal::U32(50)]).unwrap()
}
fn authorization() -> SorobanAuthorizationEntry {
    let invocation = call();
    SorobanAuthorizationEntry {
        root_invocation: SorobanAuthorizedInvocation {
            function: SorobanAuthorizedFunction::ContractFn(InvokeContractArgs {
                contract_address: ScAddress::Contract(invocation.contract_id),
                function_name: invocation.function,
                args: invocation.args,
            }),
            sub_invocations: Default::default(),
        },
        ..super::invoke::credential(super::invoke::address())
    }
}
#[derive(Default)]
struct Trace(Mutex<Vec<String>>);

impl PipelineObserver for Trace {
    fn id(&self) -> &str {
        "reference"
    }
    fn observe(&self, event: PipelineEvent<'_>) {
        if let (Some(stage), Observation::Started(_)) = (event.stage, event.observation)
            && matches!(
                stage,
                BUILD_TRANSACTION_STEP_ID
                    | SIMULATE_TRANSACTION_STEP_ID
                    | SIGN_AUTH_ENTRIES_STEP_ID
                    | ASSEMBLE_FOR_ENFORCEMENT_STEP_ID
                    | ENFORCE_SIMULATION_STEP_ID
                    | ASSEMBLE_TRANSACTION_STEP_ID
                    | ENVELOPE_SIGNING_REQUIREMENTS_STEP_ID
                    | SIGN_ENVELOPE_STEP_ID
                    | SEND_TRANSACTION_STEP_ID
                    | PARSE_CLASSIC_TRANSACTION_OUTCOME_STEP_ID
            )
        {
            self.0.lock().unwrap().push(stage.into());
        }
    }
}
impl Trace {
    fn attach(rpc: &Rpc) -> (Client, Arc<Self>) {
        let trace = Arc::new(Self::default());
        let mut client = rpc.client();
        client.observe(trace.clone());
        (client, trace)
    }
    fn captured(&self, rpc: &Rpc) -> Value {
        let calls = rpc.calls.lock().unwrap();
        let methods: Vec<&str> = calls
            .iter()
            .map(|(name, params)| {
                let key = LedgerKey::Account(keys::account(&signer().public_key()));
                if name == "getLedgerEntries" && params["keys"] == json!([text(&key)]) {
                    "getAccount"
                } else {
                    name.as_str()
                }
            })
            .collect();
        let envelopes: Vec<_> = calls
            .iter()
            .filter_map(|(_, params)| params.get("transaction"))
            .collect();
        let polls: Vec<_> = calls
            .iter()
            .filter_map(|(_, params)| params.get("hash"))
            .collect();
        json!({"stages":*self.0.lock().unwrap(),"envelopes":envelopes,"polls":polls,"rpc":methods})
    }
    fn submitted(&self, rpc: &Rpc, submission: &Submission) -> Value {
        let mut trace = self.captured(rpc);
        trace["hash"] = json!(submission.hash);
        trace["ledger"] = json!(submission.ledger);
        trace["createdAt"] = json!(submission.created_at);
        if let Some(value) = &submission.return_value {
            trace["value"] = json!(text(value));
        }
        trace
    }
}

#[tokio::test]
async fn read_matches_the_simulation_only_envelope_and_return_value() {
    let rpc = Rpc::new([simulation(20_000, &[])]);
    let (client, trace) = Trace::attach(&rpc);
    let input = ReadFromContractInput::from(call().operation()).source(signer().public_key());
    let value = client.read(input).await.unwrap();
    let mut result = trace.captured(&rpc);
    result["value"] = json!(text(&value));
    assert_eq!(result, reference("read"));
}

#[tokio::test]
async fn classic_matches_the_signature_hash_and_confirmation_evidence() {
    let rpc = Rpc::new([source(), pending(), confirmed()]);
    let (client, trace) = Trace::attach(&rpc);
    let result = client
        .classic(TransactionConfig::signed_by(&signer()).operation(payment()))
        .await
        .unwrap();
    let mut data = trace.submitted(&rpc, &result.submission);
    data["fee"] = json!(result.fee_charged.to_string());
    assert_eq!(data, reference("classic"));
}
#[tokio::test(start_paused = true)]
async fn pending_transaction_polls_the_same_hash_without_another_submit() {
    let rpc = Rpc::new([
        source(),
        pending(),
        json!({"status":"NOT_FOUND"}),
        confirmed(),
    ]);
    let (client, trace) = Trace::attach(&rpc);
    let result = client
        .classic(TransactionConfig::signed_by(&signer()).operation(payment()))
        .await
        .unwrap();
    let mut data = trace.submitted(&rpc, &result.submission);
    data["fee"] = json!(result.fee_charged.to_string());
    assert_eq!(data, reference("poll"));
}

#[tokio::test]
async fn duplicate_acknowledgement_stops_before_polling() {
    let rpc = Rpc::new([source(), json!({"status":"DUPLICATE"})]);
    let (client, trace) = Trace::attach(&rpc);
    let error = client
        .classic(TransactionConfig::signed_by(&signer()).operation(payment()))
        .await
        .unwrap_err();
    let mut data = trace.captured(&rpc);
    data["error"] = json!(error.code);
    assert_eq!(data, reference("rejected"));
}

#[tokio::test]
async fn lost_send_response_is_not_automatically_retried() {
    let rpc = Rpc::new([source()]);
    rpc.push(Err(GEN_000.error("disconnected")));
    let (client, trace) = Trace::attach(&rpc);
    let error = client
        .classic(TransactionConfig::signed_by(&signer()).operation(payment()))
        .await
        .unwrap_err();
    let mut data = trace.captured(&rpc);
    data["error"] = json!(error.code);
    assert_eq!(data, reference("transport"));
}

#[tokio::test]
async fn ordinary_invocation_reuses_the_recording_and_confirms_the_signed_envelope() {
    let rpc = Rpc::new([
        source(),
        simulation(20_000, &[]),
        latest(),
        pending(),
        invoked(),
    ]);
    let (client, trace) = Trace::attach(&rpc);
    let submitted = client
        .invoke(TransactionConfig::signed_by(&signer()).operation(call().operation()))
        .await
        .unwrap();
    assert_eq!(trace.submitted(&rpc, &submitted), reference("invoke"));
}

#[tokio::test]
async fn delegated_invocation_matches_both_simulations_authorization_and_final_resource_bid() {
    let rpc = Rpc::new([
        source(),
        simulation(20_000, &[authorization()]),
        latest(),
        simulation(30_000, &[]),
        pending(),
        invoked(),
    ]);
    let (client, trace) = Trace::attach(&rpc);
    let mut config = super::invoke::delegated();
    config.sequence = None;
    let submitted = client
        .invoke(config.operation(call().operation()))
        .await
        .unwrap();
    assert_eq!(trace.submitted(&rpc, &submitted), reference("delegated"));
}

#[tokio::test]
async fn failed_simulation_preserves_the_domain_error_and_skips_signing() {
    let rpc = Rpc::new([source()]);
    rpc.push(Err(GEN_000.error("disconnected")));
    let (client, trace) = Trace::attach(&rpc);
    let error = client
        .invoke(TransactionConfig::signed_by(&signer()).operation(call().operation()))
        .await
        .unwrap_err();
    let mut data = trace.captured(&rpc);
    data["error"] = json!(error.code);
    assert_eq!(data, reference("simulationError"));
}
