use super::*;
use demo::{
    Counter,
    methods::{self, IncrementArgs},
    types::{CounterError, CounterStatus, CounterSummary},
};
fn summary() -> CounterSummary {
    CounterSummary {
        count: 7,
        status: CounterStatus::Counting,
    }
}

#[tokio::test]
async fn reads_count_with_no_arguments() {
    let rpc = Rpc::new([simulate(ScVal::U32(7))]);
    let c = Counter::from_id(rpc.client(), id()).unwrap();
    let count: u32 = c.get_count().read().await.unwrap();
    assert_eq!(count, 7);
    assert_eq!(rpc.called(), ["simulateTransaction"]);
}

#[tokio::test]
async fn structured_summary() {
    let rpc = Rpc::new([simulate(summary().to_scval().unwrap())]);
    let c = Counter::from_id(rpc.client(), id()).unwrap();
    assert_eq!(c.summary().read().await.unwrap(), summary());
}

#[tokio::test]
async fn echo_call_contains_struct_fields() {
    let val = summary().to_scval().unwrap();
    let rpc = Rpc::new([simulate(val.clone())]);
    let c = Counter::from_id(rpc.client(), id()).unwrap();
    let call = c.echo_summary(summary()).call().unwrap();
    assert_eq!(call.args.as_slice(), [val]);
    assert_eq!(c.echo_summary(summary()).read().await.unwrap(), summary());
}

#[tokio::test]
async fn simulate_increment_reads_untagged_success() {
    let rpc = Rpc::new([simulate(ScVal::U32(4))]);
    let c = Counter::from_id(rpc.client(), id()).unwrap();
    assert_eq!(c.increment(4).read().await.unwrap(), AbiResult::Ok(4));
}

#[tokio::test]
async fn invoke_increment_keeps_original_success_and_metadata() {
    let rpc = invoke_rpc(ScVal::U32(9));
    let c = Counter::from_id(rpc.client(), id()).unwrap();
    let result = c.increment(2).invoke(config()).await.unwrap();
    assert_eq!(result.value, Some(AbiResult::Ok(9)));
    assert_eq!(result.submission.ledger, 411);
    assert_eq!(result.submission.return_value, Some(ScVal::U32(9)));
    assert_eq!(
        rpc.called(),
        [
            "simulateTransaction",
            "getLatestLedger",
            "sendTransaction",
            "getTransaction"
        ]
    );
}

#[tokio::test]
async fn invoke_get_count() {
    let rpc = invoke_rpc(ScVal::U32(9));
    let c = Counter::from_id(rpc.client(), id()).unwrap();
    assert_eq!(c.get_count().invoke(config()).await.unwrap().value, Some(9));
}

#[tokio::test]
async fn invoke_summary() {
    let rpc = invoke_rpc(summary().to_scval().unwrap());
    let c = Counter::from_id(rpc.client(), id()).unwrap();
    assert_eq!(
        c.summary().invoke(config()).await.unwrap().value,
        Some(summary())
    );
}

#[tokio::test]
async fn invoke_echo_summary() {
    let rpc = invoke_rpc(summary().to_scval().unwrap());
    let c = Counter::from_id(rpc.client(), id()).unwrap();
    let prior = c
        .echo_summary(summary())
        .invoke_raw(config())
        .await
        .unwrap();
    let decoded = c.echo_summary(summary()).decode(prior.clone()).unwrap();
    assert_eq!(decoded.submission, prior);
    assert_eq!(decoded.value, Some(summary()));
}

#[test]
fn typed_error_result_round_trip() {
    let c = Counter::from_id(client(), id()).unwrap();
    let wire = ScVal::Error(ScError::Contract(2));
    let prior = receipt(wire.clone());
    let decoded = c.increment(1).decode(prior.clone()).unwrap();
    assert_eq!(
        decoded.value,
        Some(AbiResult::Err(CounterError::LimitExceeded))
    );
    assert_eq!(decoded.submission, prior);
    assert_eq!(decoded.value.unwrap().to_scval().unwrap(), wire);
}

#[test]
fn invalid_result_is_not_a_valid_count() {
    let c = Counter::from_id(client(), id()).unwrap();
    let err = c
        .increment(1)
        .decode(receipt(ScVal::Error(ScError::Contract(99))))
        .unwrap_err();
    assert!(err.data().is_some());
}

#[test]
fn explicit_error_ownership_by_default() {
    let c = Counter::from_id(client(), id()).unwrap();
    assert_eq!(c.read_pipe.plugins().count(), 0);
    assert_eq!(c.invoke_pipe.plugins().count(), 0);
    assert_eq!(c.spec().unwrap(), &Spec::from_wasm(DEMO).unwrap());
}

#[tokio::test]
async fn opt_in_errors_for_both_pipelines() {
    let c = Counter::from_id(client(), id())
        .unwrap()
        .with_errors(ErrorScope::ThisContract)
        .await
        .unwrap();
    assert_eq!(
        c.invoke_pipe.plugins().next().unwrap().id(),
        CONTRACT_ERROR_MATCHER_PLUGIN_ID
    );
    assert_eq!(
        c.read_pipe.plugins().next().unwrap().id(),
        CONTRACT_ERROR_MATCHER_PLUGIN_ID
    );
}

#[tokio::test]
async fn keeps_existing_error_handler() {
    let mut raw = client().contract(id());
    raw.read_pipe = raw
        .read_pipe
        .with_plugin(ContractErrorMatcher::new(Default::default()));
    let mut c = Counter::from_contract(raw).unwrap();
    let err = c
        .load_contract_errors(MatchStrategy::Any)
        .await
        .unwrap_err();
    assert!(err.is(CONTR_012));
    assert_eq!(c.read_pipe.plugins().count(), 1);
    assert_eq!(c.invoke_pipe.plugins().count(), 0);
}

#[test]
fn independent_id_and_wasm_clients() {
    let mut from_wasm = Counter::from_wasm(client(), DEMO).unwrap();
    let from_id = Counter::from_id(client(), id()).unwrap();
    assert!(from_wasm.id().is_err());
    assert!(from_id.wasm().is_err());
    assert_eq!(from_wasm.spec().unwrap(), from_id.spec().unwrap());
    let other = ContractId(Hash([9; 32]));
    from_wasm.bind(other.clone()).unwrap();
    assert_eq!(from_wasm.id().unwrap(), &other);
    assert_eq!(from_id.id().unwrap(), &id());
}

#[test]
fn bind_named_arguments_preserves_canonical_name() {
    let c = Counter::from_id(client(), id()).unwrap();
    let arg = IncrementArgs { by: 3 };
    let method = c.bind_method(&arg);
    assert_eq!(method.name(), methods::INCREMENT);
    assert_eq!(IncrementArgs::NAME, "increment");
    assert_eq!(arg.encode().unwrap(), [ScVal::U32(3)]);
    assert_eq!(
        method.operation().unwrap(),
        c.increment(3).operation().unwrap()
    );
}

#[tokio::test]
async fn raw_dispatch_survives_unknown_enum() {
    let raw = values::record([("count", ScVal::U32(7)), ("status", ScVal::U32(25))]).unwrap();
    let rpc = Rpc::new([simulate(raw.clone()), simulate(raw.clone())]);
    let c = Counter::from_id(rpc.client(), id()).unwrap();
    assert_eq!(c.summary().read_raw().await.unwrap(), raw);
    assert!(c.summary().read().await.is_err());
}

#[tokio::test]
async fn wasm_call_requires_a_deployment() {
    let c = Counter::from_wasm(client(), DEMO).unwrap();
    let err = c.get_count().read().await.unwrap_err();
    assert!(err.is(CONTR_005));
}

#[tokio::test]
async fn failure_from_rpc_is_preserved() {
    let rpc = Rpc::default();
    rpc.push(Err(GEN_000.error("offline")));
    let c = Counter::from_id(rpc.client(), id()).unwrap();
    let err = c.get_count().read().await.unwrap_err();
    use std::error::Error;
    assert!(err.is(SIM_002));
    assert!(
        err.source()
            .unwrap()
            .downcast_ref::<stellar_colibri::ColibriError>()
            .unwrap()
            .is(GEN_000)
    );
}
#[test]
fn prepared_error_map_preserves_caller_names() {
    let mut map = demo::constants::error_map().unwrap();
    map.get_mut(&1).unwrap().message = "Must be positive".into();
    let c = Counter::from_id(client(), id())
        .unwrap()
        .with_error_map(ErrorScope::ThisContract, map)
        .unwrap();
    assert_eq!(c.read_pipe.plugins().count(), 1);
    assert_eq!(c.invoke_pipe.plugins().count(), 1);
    let pristine = demo::constants::error_map().unwrap();
    assert_eq!(pristine[&1].name.as_deref(), Some("InvalidIncrement"));
    assert_ne!(pristine[&1].message, "Must be positive");
}

#[test]
fn explicit_map_cannot_replace_an_existing_plugin() {
    let mut c = Counter::from_id(client(), id()).unwrap();
    c.invoke_pipe = c
        .invoke_pipe
        .with_plugin(ContractErrorMatcher::new(Default::default()));
    assert!(
        c.install_error_map(
            ErrorScope::ThisContract,
            demo::constants::error_map().unwrap()
        )
        .unwrap_err()
        .is(CONTR_012)
    );
    assert_eq!(c.read_pipe.plugins().count(), 0);
}

#[test]
fn contract_bound_map_requires_deployment() {
    let mut c = Counter::from_wasm(client(), DEMO).unwrap();
    assert!(
        c.install_error_map(
            ErrorScope::ThisContract,
            demo::constants::error_map().unwrap()
        )
        .unwrap_err()
        .is(CONTR_005)
    );
    assert_eq!(c.read_pipe.plugins().count(), 0);
}
