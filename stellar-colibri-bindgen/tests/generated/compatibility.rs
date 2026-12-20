use super::*;
use protocol28::{Protocol28, events::*, types::State};
use stellar_colibri::event::{Event, EventId, EventType};

fn empty() -> State {
    State {
        a: None,
        b: 7,
        c: None,
    }
}
fn short() -> ScVal {
    values::record([("b", ScVal::U32(7))]).unwrap()
}
fn wire_event(index: usize) -> Event {
    let data: Value = serde_json::from_str(include_str!(
        "../../../verification/fixtures/events/protocol-28-events.json"
    ))
    .unwrap();
    assert_eq!(data["wasmSha256"], hex::encode(stellar_colibri::hash(P28)));
    let row = &data["events"][index];
    let decode = |name: &str| {
        wire::decode::<ScVal>(&hex::decode(row[name].as_str().unwrap()).unwrap()).unwrap()
    };
    Event {
        id: EventId::from_parts(4001, 3, 1, 1).unwrap(),
        event_type: EventType::Contract,
        ledger: 4001,
        ledger_closed_at: "1721910531".into(),
        transaction_index: 3,
        operation_index: 1,
        in_successful_contract_call: Some(true),
        tx_hash: "ab".repeat(32),
        contract_id: Some(id()),
        scval_topics: values::vector_ref(&decode("topics")).unwrap().to_vec(),
        scval_value: decode("data"),
    }
}
fn bound() -> Protocol28 {
    Protocol28::from_id(client(), id()).unwrap()
}

#[tokio::test]
async fn omitted_fields_decode_as_options() {
    let rpc = Rpc::new([simulate(short())]);
    let c = Protocol28::from_id(rpc.client(), id()).unwrap();
    let args = c.echo(empty()).call().unwrap().args;
    assert_eq!(
        args.as_slice(),
        [values::record([("a", ScVal::Void), ("b", ScVal::U32(7)), ("c", ScVal::Void)]).unwrap()]
    );
    let state: State = c.echo(empty()).read().await.unwrap();
    assert_eq!(state, empty());
}

#[tokio::test]
async fn sparse_output_has_both_native_and_wire_forms() {
    let rpc = invoke_rpc(short());
    let c = Protocol28::from_id(rpc.client(), id()).unwrap();
    let out = c.echo(empty()).invoke(config()).await.unwrap();
    assert_eq!(out.value, Some(empty()));
    assert_eq!(out.submission.return_value, Some(short()));
}

#[tokio::test]
async fn optional_update() {
    let rpc = Rpc::new([simulate(ScVal::Void)]);
    let c = Protocol28::from_id(rpc.client(), id()).unwrap();
    assert_eq!(
        c.updates(None, 7).call().unwrap().args.as_slice(),
        [ScVal::Void, ScVal::U32(7)]
    );
    let (): () = c.updates(None, 7).read().await.unwrap();
}

#[tokio::test]
async fn optional_update_receipt() {
    let rpc = invoke_rpc(ScVal::Void);
    let c = Protocol28::from_id(rpc.client(), id()).unwrap();
    let out = c.updates(None, 7).invoke(config()).await.unwrap();
    assert_eq!(out.value, Some(()));
    assert_eq!(out.submission.return_value, Some(ScVal::Void));
}

#[tokio::test]
async fn transfer_to_contract() {
    let rpc = Rpc::new([simulate(ScVal::Void)]);
    let c = Protocol28::from_id(rpc.client(), id()).unwrap();
    let from = ScAddress::Account(AccountId::default());
    let to = ScAddress::Contract(id());
    let method = c.transfers(from.clone(), to.clone(), None);
    assert_eq!(
        method.clone().call().unwrap().args.as_slice(),
        [ScVal::Address(from), ScVal::Address(to), ScVal::Void]
    );
    let (): () = method.read().await.unwrap();
}

#[tokio::test]
async fn transfer_to_contract_receipt() {
    let rpc = invoke_rpc(ScVal::Void);
    let c = Protocol28::from_id(rpc.client(), id()).unwrap();
    let out = c
        .transfers(
            ScAddress::Account(AccountId::default()),
            ScAddress::Contract(id()),
            None,
        )
        .invoke(config())
        .await
        .unwrap();
    assert_eq!(out.value, Some(()));
    assert_eq!(out.submission.return_value, Some(ScVal::Void));
}

#[tokio::test]
async fn transfer_with_muxed_id() {
    let rpc = Rpc::new([simulate(ScVal::Void)]);
    let c = Protocol28::from_id(rpc.client(), id()).unwrap();
    let from = ScAddress::Account(AccountId::default());
    let to = ScAddress::Contract(id());
    let method = c.transfers(from.clone(), to.clone(), Some(42));
    assert_eq!(
        method.clone().call().unwrap().args.as_slice(),
        [ScVal::Address(from), ScVal::Address(to), ScVal::U64(42)]
    );
    let (): () = method.read().await.unwrap();
}

#[tokio::test]
async fn transfer_with_muxed_id_receipt() {
    let rpc = invoke_rpc(ScVal::Void);
    let c = Protocol28::from_id(rpc.client(), id()).unwrap();
    let out = c
        .transfers(
            ScAddress::Account(AccountId::default()),
            ScAddress::Contract(id()),
            Some(42),
        )
        .invoke(config())
        .await
        .unwrap();
    assert_eq!(out.value, Some(()));
    assert_eq!(out.submission.return_value, Some(ScVal::Void));
}

#[tokio::test]
async fn empty_error_map_does_not_claim_ownership() {
    let c = bound().with_errors(ErrorScope::ThisContract).await.unwrap();
    assert!(protocol28::constants::error_map().unwrap().is_empty());
    assert_eq!(c.read_pipe.plugins().count(), 0);
    assert_eq!(c.invoke_pipe.plugins().count(), 0);
}

#[test]
fn explicit_caller_matcher_survives_binding() {
    let mut raw = client().contract(id());
    raw.invoke_pipe = raw
        .invoke_pipe
        .with_plugin(ContractErrorMatcher::new(Default::default()));
    let c = Protocol28::from_contract(raw).unwrap();
    assert_eq!(c.invoke_pipe.plugins().count(), 1);
    assert_eq!(
        c.invoke_pipe.plugins().next().unwrap().id(),
        CONTRACT_ERROR_MATCHER_PLUGIN_ID
    );
    assert_eq!(c.read_pipe.plugins().count(), 0);
}

#[test]
fn independent_specs_and_registries() {
    let mut local = Protocol28::from_wasm(client(), P28).unwrap();
    let remote = Protocol28::new(client(), ContractSource::Id(id())).unwrap();
    assert_eq!(local.spec().unwrap(), remote.spec().unwrap());
    assert_eq!(local.wasm().unwrap(), P28);
    assert!(remote.wasm().is_err());
    let other = ContractId(Hash([7; 32]));
    local.bind(other).unwrap();
    assert_ne!(local.id().unwrap(), remote.id().unwrap());
    assert_ne!(
        SparseUpdateTopics::default()
            .filter(&local)
            .unwrap()
            .to_raw_event_filter()
            .unwrap(),
        SparseUpdateTopics::default()
            .filter(&remote)
            .unwrap()
            .to_raw_event_filter()
            .unwrap()
    );
}

#[test]
fn sparse_wire() {
    let c = bound();
    let event = wire_event(0);
    assert_eq!(
        SparseUpdate::from_event(&c, &event).unwrap(),
        SparseUpdate { a: None, b: 7 }
    );
    assert_eq!(
        DenseUpdate::from_event(&c, &event).unwrap(),
        DenseUpdate { a: None, b: 7 }
    );
    assert!(c.events().unwrap().parse(&event).unwrap_err().is(CEV_005));
}

#[test]
fn dense_wire() {
    let event = wire_event(1);
    assert_eq!(
        DenseUpdate::try_from_event(&bound(), &event).unwrap(),
        Some(DenseUpdate { a: None, b: 7 })
    );
}

#[test]
fn ordinary_transfer() {
    let event = wire_event(2);
    let data = Transfer::from_event(&bound(), &event).unwrap();
    assert_eq!(data.amount, 7);
    assert_eq!(ScVal::Address(data.from), event.scval_topics[1]);
    assert_eq!(ScVal::Address(data.to), event.scval_topics[2]);
}

#[test]
fn omitted_muxed_id() {
    let event = wire_event(3);
    let c = bound();
    let data = MuxedTransfer::from_event(&c, &event).unwrap();
    assert_eq!(data.amount, 7);
    assert_eq!(data.to_muxed_id, None);
    assert_eq!(Transfer::from_event(&c, &event).unwrap().amount, 7);
}

#[test]
fn ordinary_wire_before_id() {
    let event = wire_event(4);
    let c = bound();
    assert_eq!(
        MuxedTransfer::from_event(&c, &event).unwrap().to_muxed_id,
        None
    );
    assert!(
        TransferTopics::default()
            .filter(&c)
            .unwrap()
            .to_raw_event_filter()
            .unwrap()["topics"]
            .is_array()
    );
}

#[test]
fn typed_muxed_destination() {
    let event = wire_event(5);
    let data = MuxedTransfer::from_event(&bound(), &event).unwrap();
    assert_eq!(data.to_muxed_id, Some(42));
    assert_eq!(data.amount, 7);
}

#[test]
fn unrelated_event_returns_none() {
    assert!(
        SparseUpdate::try_from_event(&bound(), &wire_event(2))
            .unwrap()
            .is_none()
    );
}

#[test]
fn wrong_contract_rejected() {
    let mut event = wire_event(0);
    event.contract_id = Some(ContractId(Hash([2; 32])));
    assert!(
        SparseUpdate::from_event(&bound(), &event)
            .unwrap_err()
            .is(CEV_003)
    );
}
