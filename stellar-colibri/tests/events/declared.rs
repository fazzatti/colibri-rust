use super::*;
use ScSpecEntry::EventV0;
use ScSpecEventDataFormat as Format;
use ScSpecTypeDef as T;
use serde_json::Value;
use std::sync::Arc;
use stellar_colibri::{
    Client, NetworkConfig, Spec,
    contract::events::*,
    spec::{StructFields, option, user_type},
};
fn field(name: &str, type_: T) -> ScSpecEventParamV0 {
    ScSpecEventParamV0 {
        name: name.try_into().unwrap(),
        type_,
        ..Default::default()
    }
}
fn topic(name: &str, ty: T) -> ScSpecEventParamV0 {
    ScSpecEventParamV0 {
        location: ScSpecEventParamLocationV0::TopicList,
        ..field(name, ty)
    }
}
fn declaration(
    name: &str,
    prefix: &[&str],
    params: Vec<ScSpecEventParamV0>,
    data_format: Format,
) -> ScSpecEventV0 {
    ScSpecEventV0 {
        name: name.try_into().unwrap(),
        prefix_topics: prefix
            .iter()
            .map(|v| ScSymbol::try_from(*v).unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap(),
        params: params.try_into().unwrap(),
        data_format,
        ..Default::default()
    }
}
fn transfer(name: &str, format: Format) -> ScSpecEventV0 {
    declaration(
        name,
        &["transfer"],
        vec![topic("owner", T::Symbol), field("amount", T::I128)],
        format,
    )
}
fn config() -> ContractEventOptions {
    ContractEventOptions {
        contract_id: Some(id()),
        ..Default::default()
    }
}
fn definition(format: Format) -> ContractEventDefinition {
    ContractEventDefinition::new(&Spec::default(), &transfer("Transfer", format), config()).unwrap()
}
fn simple() -> ContractEventDefinition {
    definition(Format::Map)
}
fn sample(value: ScVal) -> Event {
    event(vec![symbol("transfer"), symbol("alice")], value)
}
fn update(name: &str) -> ScSpecEntry {
    EventV0(declaration(
        "Update",
        &["update"],
        vec![field(name, option(T::U32))],
        Format::Map,
    ))
}
fn evolution() -> ContractEventRegistry {
    let spec = Spec::new([EventV0(declaration(
        "Update",
        &["update"],
        vec![field("a", option(T::U32)), field("b", T::U32)],
        Format::Map,
    ))]);
    ContractEventRegistry::new(&spec, Default::default()).unwrap()
}
fn nested() -> Spec {
    Spec::new([
        schemas::structure("State", vec![("a", option(T::U32)), ("b", T::U32)]),
        EventV0(declaration(
            "Update",
            &["update"],
            vec![field("state", user_type("State").unwrap())],
            Format::Map,
        )),
    ])
}
fn sparse() -> ScVal {
    values::record([("b", ScVal::U32(7))]).unwrap()
}
fn empty() -> ScVal {
    ScVal::Map(Some(Default::default()))
}
fn nested_event() -> Event {
    event(
        vec![symbol("update")],
        values::record([("state", sparse())]).unwrap(),
    )
}
fn same_type(ty: T) -> ContractEventDefinition {
    let def = declaration(
        "Same",
        &["transfer"],
        vec![topic("owner", ty.clone()), field("amount", ty)],
        Format::Map,
    );
    ContractEventDefinition::new(&Spec::default(), &def, config()).unwrap()
}
fn same(raw: ScVal) -> Event {
    event(
        vec![symbol("transfer"), raw.clone()],
        values::record([("amount", raw)]).unwrap(),
    )
}
fn mux() -> ScVal {
    ScVal::Address(ScAddress::MuxedAccount(MuxedEd25519Account {
        id: 7,
        ed25519: Uint256([0; 32]),
    }))
}

#[test]
fn missing_optional_becomes_null() {
    let e = event(vec![symbol("update")], sparse());
    let data = evolution().parse(&e).unwrap().unwrap();
    assert_eq!(json!(data.fields), json!({"a":null,"b":7}));
    assert_eq!(data.scval_value, sparse())
}

#[test]
fn additive_data_preserves_wire() {
    let raw = values::record([
        ("a", ScVal::Void),
        ("b", ScVal::U32(7)),
        ("z", ScVal::U32(8)),
    ])
    .unwrap();
    let e = event(vec![symbol("update")], raw.clone());
    let data = evolution().parse(&e).unwrap().unwrap();
    assert_eq!(json!(data.fields), json!({"a":null,"b":7}));
    assert_eq!(data.scval_value, raw)
}

#[test]
fn required_field_is_still_mandatory() {
    assert!(
        evolution()
            .parse(&event(vec![symbol("update")], empty()))
            .unwrap()
            .is_none()
    )
}

#[test]
fn optional_ambiguity() {
    let registry =
        ContractEventRegistry::new(&Spec::new([update("a"), update("b")]), config()).unwrap();
    let error = registry
        .parse(&event(vec![symbol("update")], empty()))
        .unwrap_err();
    assert!(error.is(CEV_005));
    assert_eq!(
        error.data().unwrap()["matches"],
        json!(["Update", "Update"])
    )
}

#[test]
fn nested_sparse_struct() {
    let registry = ContractEventRegistry::new(&nested(), config()).unwrap();
    let e = nested_event();
    let decoded = registry.parse(&e).unwrap().unwrap();
    assert_eq!(decoded.fields["state"], json!({"a":null,"b":7}))
}

#[test]
fn duplicate_event_map_key() {
    let registry = ContractEventRegistry::new(&nested(), config()).unwrap();
    let entry = ScMapEntry {
        key: symbol("state"),
        val: sparse(),
    };
    let raw = ScVal::Map(Some(ScMap(vec![entry.clone(), entry].try_into().unwrap())));
    assert!(
        registry
            .parse(&event(vec![symbol("update")], raw))
            .unwrap()
            .is_none()
    )
}

#[test]
fn strict_nested_struct() {
    let registry = ContractEventRegistry::new(
        &nested(),
        ContractEventOptions {
            struct_fields: StructFields::Strict,
            ..config()
        },
    )
    .unwrap();
    assert!(registry.parse(&nested_event()).unwrap().is_none())
}

#[test]
fn five_topics_locally() {
    let declaration = declaration(
        "Long",
        &["one"],
        vec![
            topic("two", T::Symbol),
            topic("three", T::Symbol),
            topic("four", T::Symbol),
            topic("five", T::Symbol),
        ],
        Format::Map,
    );
    let def = ContractEventDefinition::new(&Spec::default(), &declaration, config()).unwrap();
    let e = event(
        vec![
            symbol("one"),
            symbol("two"),
            symbol("three"),
            symbol("four"),
            symbol("five"),
        ],
        empty(),
    );
    assert_eq!(def.from_event(&e).unwrap().fields["five"], "five");
    assert!(def.to_topic_filter(&json!({})).unwrap_err().is(CEV_004))
}

#[test]
fn extended_failure_propagates() {
    struct Broken;
    impl EventDecoder for Broken {
        fn decode(&self, _: &dyn EventSource) -> stellar_colibri::Result<Fields> {
            Err(CONTR_005.error("Custom decoder failed"))
        }
    }
    let error = Broken.try_decode(&updated()).unwrap_err();
    assert!(error.is(CONTR_005));
    assert!(error.to_string().contains("Custom decoder failed"))
}

#[test]
fn unnamed_binding() {
    let spec = Spec::new([EventV0(transfer("", Format::Map))]);
    let registry = ContractEventRegistry::new(&spec, config()).unwrap();
    assert_eq!(registry.by_key("event").unwrap().name(), "");
    assert_eq!(registry.get("").unwrap().binding().key, "event")
}

#[test]
fn address_account() {
    let def = same_type(T::Address);
    let e = same(address());
    assert_eq!(
        def.from_event(&e).unwrap().fields["owner"],
        account().to_string()
    );
    assert!(
        e.matches(&[def
            .to_event_filter(&json!({"owner":account().to_string()}))
            .unwrap()])
            .unwrap()
    )
}

#[test]
fn address_contract() {
    let def = same_type(T::Address);
    let e = same(contract());
    assert_eq!(
        def.from_event(&e).unwrap().fields["amount"],
        id().to_string()
    );
    assert!(
        e.matches(&[def.to_event_filter_raw(&[("owner", contract())]).unwrap()])
            .unwrap()
    )
}

#[test]
fn ordinary_type_rejects_mux() {
    let def = same_type(T::Address);
    let e = same(mux());
    assert!(def.from_event(&e).unwrap_err().is(CEV_003));
    assert!(def.try_from_event(&e).unwrap().is_none());
    assert!(
        def.to_event_filter_raw(&[("owner", mux())])
            .unwrap_err()
            .is(CEV_004)
    )
}

#[test]
fn mux_type_account() {
    let def = same_type(T::MuxedAddress);
    let e = same(address());
    assert_eq!(
        def.from_event(&e).unwrap().fields["owner"],
        account().to_string()
    );
    assert!(
        e.matches(&[def.to_event_filter_raw(&[("owner", address())]).unwrap()])
            .unwrap()
    )
}

#[test]
fn mux_type_contract() {
    let def = same_type(T::MuxedAddress);
    let e = same(contract());
    assert_eq!(
        def.from_event(&e).unwrap().fields["amount"],
        id().to_string()
    );
    assert!(
        e.matches(&[def.to_event_filter_raw(&[("owner", contract())]).unwrap()])
            .unwrap()
    )
}

#[test]
fn mux_type_mux() {
    let def = same_type(T::MuxedAddress);
    let e = same(mux());
    let decoded = def.from_event(&e).unwrap();
    assert!(decoded.fields["owner"].as_str().unwrap().starts_with('M'));
    assert!(
        e.matches(&[def.to_event_filter_raw(&[("owner", mux())]).unwrap()])
            .unwrap()
    )
}

#[test]
fn structured_map_payload() {
    let e = sample(amount_map());
    let def = simple();
    let decoded = def.from_event(&e).unwrap();
    assert_eq!(decoded.get("amount"), Some(&json!(1000000)));
    assert_eq!(decoded.fields["owner"], "alice");
    assert_eq!(decoded.tx_hash, e.tx_hash);
    assert_eq!(decoded.id, e.id);
    assert!(def.is(&e));
    assert_eq!(def.try_from_event(&e).unwrap(), Some(decoded));
    assert!(
        e.matches(&[def.to_event_filter(&json!({"owner":"alice"})).unwrap()])
            .unwrap()
    )
}

#[test]
fn vector_payload() {
    let e = sample(values::vector(vec![amount()]).unwrap());
    let def = definition(Format::Vec);
    let decoded = def.from_event(&e).unwrap();
    assert_eq!(decoded.fields["amount"], 1000000);
    assert_eq!(decoded.scval_value, e.scval_value);
    assert!(std::ptr::eq(decoded.event, &e))
}

#[test]
fn single_payload() {
    let e = sample(amount());
    let def = definition(Format::SingleValue);
    let decoded = def.from_event(&e).unwrap();
    assert_eq!(decoded.fields["amount"], 1000000);
    assert_eq!(decoded.id, e.id)
}

#[test]
fn vec_requires_vector() {
    assert!(
        definition(Format::Vec)
            .from_event(&sample(amount()))
            .unwrap_err()
            .is(CEV_003)
    )
}

#[test]
fn vec_exact_arity() {
    assert!(!definition(Format::Vec).is(&sample(values::vector(vec![]).unwrap())))
}

#[test]
fn wildcard_for_unconstrained() {
    assert_eq!(
        simple().to_topic_filter(&json!({})).unwrap(),
        [Segment::Exact(symbol("transfer")), Segment::Any]
    )
}

#[test]
fn typed_bound_topic() {
    let v = Spec::default()
        .codec(&T::Symbol)
        .unwrap()
        .bind(&json!("alice"))
        .unwrap();
    assert_eq!(
        simple().to_topic_filter_bound(&[("owner", v)]).unwrap(),
        simple().to_topic_filter(&json!({"owner":"alice"})).unwrap()
    )
}

#[test]
fn mismatched_typed_topic() {
    let v = Spec::default()
        .codec(&T::String)
        .unwrap()
        .bind(&json!("alice"))
        .unwrap();
    assert!(
        simple()
            .to_topic_filter_bound(&[("owner", v)])
            .unwrap_err()
            .is(CEV_004)
    )
}

#[test]
fn data_name_cannot_filter() {
    assert!(
        simple()
            .to_topic_filter(&json!({"amount":1}))
            .unwrap_err()
            .is(CEV_004)
    )
}

#[test]
fn wrong_topic_wire_type() {
    assert!(
        simple()
            .to_topic_filter(&json!({"owner":1}))
            .unwrap_err()
            .is(CEV_004)
    )
}

#[test]
fn duplicate_topic() {
    assert!(
        simple()
            .to_topic_filter_raw(&[("owner", symbol("a")), ("owner", symbol("b"))])
            .unwrap_err()
            .is(CEV_004)
    )
}

#[test]
fn duplicate_bound_topic() {
    let v = Spec::default()
        .codec(&T::Symbol)
        .unwrap()
        .bind(&json!("x"))
        .unwrap();
    assert!(
        simple()
            .to_topic_filter_bound(&[("owner", v.clone()), ("owner", v)])
            .unwrap_err()
            .is(CEV_004)
    )
}

#[test]
fn filter_requires_named_object() {
    assert!(
        simple()
            .to_topic_filter(&Value::Null)
            .unwrap_err()
            .is(CEV_004)
    )
}

#[test]
fn error_value_topics() {
    let def = same_type(T::Error);
    let e = same(ScVal::Error(ScError::Contract(7)));
    let decoded = def.from_event(&e).unwrap();
    assert_eq!(
        decoded.fields["owner"],
        json!({"type":"sceContract","code":7})
    );
    assert_eq!(decoded.fields["amount"], decoded.fields["owner"]);
    assert!(
        e.matches(&[def
            .to_event_filter(&json!({"owner":{"type":"sceContract","code":7}}))
            .unwrap()])
            .unwrap()
    )
}

#[test]
fn missing_payload_key() {
    assert!(!simple().is(&sample(empty())))
}

#[test]
fn wrong_payload_key() {
    assert!(!simple().is(&sample(values::record([("wrong", amount())]).unwrap())))
}

#[test]
fn wrong_payload_type() {
    assert!(!simple().is(&sample(
        values::record([("amount", ScVal::U32(42))]).unwrap()
    )))
}

#[test]
fn wrong_prefix() {
    assert!(!simple().is(&event(vec![symbol("wrong"), symbol("alice")], amount_map())))
}

#[test]
fn prefix_requires_symbol() {
    assert!(!simple().is(&event(
        vec![string("transfer"), symbol("alice")],
        amount_map()
    )))
}

#[test]
fn extra_topic_rejected() {
    assert!(!simple().is(&event(
        vec![symbol("transfer"), symbol("alice"), symbol("extra")],
        amount_map()
    )))
}

#[test]
fn absent_id_does_not_match_binding() {
    let mut e = sample(amount_map());
    e.contract_id = None;
    assert!(simple().try_from_event(&e).unwrap().is_none())
}

#[test]
fn system_event_rejected() {
    let mut e = sample(amount_map());
    e.event_type = EventType::System;
    assert!(!simple().is(&e))
}

#[test]
fn occurrences_not_first_match() {
    let entry = EventV0(transfer("Transfer", Format::Map));
    let reg = ContractEventRegistry::new(&Spec::new([entry.clone(), entry]), config()).unwrap();
    assert_eq!(reg.at("Transfer", 1).unwrap().occurrence(), 1);
    assert_eq!(
        reg.by_key("Transfer_2").unwrap().binding(),
        reg.at("Transfer", 1).unwrap().binding()
    );
    assert!(reg.get("missing").unwrap_err().is(CEV_002));
    assert!(reg.parse(&sample(amount_map())).unwrap_err().is(CEV_005))
}

#[test]
fn reserved_and_invalid_keys() {
    let spec = Spec::new([
        EventV0(transfer("get", Format::Map)),
        EventV0(transfer("get_2", Format::Map)),
        EventV0(transfer("__proto__", Format::Map)),
        EventV0(transfer("1-x", Format::Map)),
        EventV0(transfer("$event", Format::Map)),
    ]);
    let registry = ContractEventRegistry::new(&spec, config()).unwrap();
    assert_eq!(
        registry
            .bindings()
            .map(|v| v.key.as_str())
            .collect::<Vec<_>>(),
        ["get_2", "get_2_2", "__proto___2", "_1_x", "$event"]
    )
}

#[test]
fn topicless_event_uses_rest() {
    let def = ContractEventDefinition::new(
        &Spec::default(),
        &declaration("Empty", &[], vec![], Format::Vec),
        Default::default(),
    )
    .unwrap();
    let e = event(vec![], values::vector(vec![]).unwrap());
    assert!(def.from_event(&e).unwrap().fields.is_empty());
    assert_eq!(def.to_topic_filter(&json!({})).unwrap(), [Segment::Rest]);
    assert!(
        e.matches(&[def.to_event_filter(&json!({})).unwrap()])
            .unwrap()
    )
}

#[test]
fn registry_without_events() {
    let registry = ContractEventRegistry::new(
        &Spec::new([schemas::procedure("example", vec![])]),
        config(),
    )
    .unwrap();
    assert!(registry.list().is_empty());
    assert!(registry.parse(&updated()).unwrap().is_none())
}

#[test]
fn duplicate_parameter_names() {
    let entry = declaration(
        "Bad",
        &[],
        vec![field("a", T::Bool), topic("a", T::U32)],
        Format::Map,
    );
    assert!(
        ContractEventRegistry::new(&Spec::new([EventV0(entry)]), config())
            .unwrap_err()
            .is(CEV_001)
    )
}

#[test]
fn bound_for_prefix_symbols_in_xdr() {
    let symbol = ScSymbol::try_from("a").unwrap();
    assert!(VecM::<ScSymbol, 2>::try_from(vec![symbol; 3]).is_err())
}

#[test]
fn single_value_has_one_field() {
    let entry = declaration("Bad", &[], vec![], Format::SingleValue);
    assert!(
        ContractEventDefinition::new(&Spec::default(), &entry, config())
            .unwrap_err()
            .is(CEV_001)
    )
}

#[test]
fn snapshot_owns_declarations() {
    let registry = {
        let spec = Spec::new([EventV0(transfer("Transfer", Format::Map))]);
        ContractEventRegistry::new(&spec, config()).unwrap()
    };
    let e = sample(amount_map());
    assert_eq!(
        registry
            .get("Transfer")
            .unwrap()
            .from_event(&e)
            .unwrap()
            .get("amount"),
        Some(&json!(1000000))
    )
}

#[test]
fn unresolved_field_type() {
    let entry = declaration(
        "Bad",
        &[],
        vec![field("a", user_type("Unknown").unwrap())],
        Format::Map,
    );
    assert!(
        ContractEventDefinition::new(&Spec::default(), &entry, config())
            .unwrap_err()
            .is(CEV_001)
    )
}

#[test]
fn invalid_key_type() {
    let raw = ScVal::Map(Some(ScMap(
        vec![ScMapEntry {
            key: ScVal::U32(1),
            val: amount(),
        }]
        .try_into()
        .unwrap(),
    )));
    assert!(!simple().is(&sample(raw)))
}

#[test]
fn raw_contract_event() {
    let e = payload(vec![symbol("transfer"), symbol("alice")], amount_map());
    let parsed = simple().from_event(&e).unwrap();
    assert_eq!(parsed.fields["owner"], "alice");
    assert_eq!(parsed.contract_id, Some(id()))
}
fn client() -> Client {
    Client::new(NetworkConfig::testnet()).unwrap()
}
const LEGACY: &[u8] =
    include_bytes!("../../../verification/fixtures/contracts/fungible_token_contract.wasm");

#[tokio::test]
async fn spec_reloads_invalidate_cached_registries() {
    let mut c = client().wasm(LEGACY);
    assert!(c.events().unwrap_err().is(CONTR_005));
    let a = c.load_events().await.unwrap();
    assert!(a.list().is_empty());
    assert!(Arc::ptr_eq(&a, &c.events().unwrap()));
    assert!(Arc::ptr_eq(&a, &c.load_events().await.unwrap()));
    c.load_spec_from_wasm().unwrap();
    assert!(!Arc::ptr_eq(&a, &c.events().unwrap()))
}

#[tokio::test]
async fn new_contract_id_rebinds_snapshot() {
    let mut c = client().wasm(LEGACY);
    let first = c.load_events().await.unwrap();
    c.bind(id()).unwrap();
    let second = c.events().unwrap();
    assert_eq!(first.contract_id(), None);
    assert_eq!(second.contract_id(), Some(&id()))
}

#[tokio::test]
async fn missing_spec_propagates() {
    let mut c = client().wasm(b"bad");
    assert!(c.load_events().await.unwrap_err().is(CONTR_019))
}

#[test]
fn event_free_wasm() {
    assert!(
        ContractEventRegistry::from_wasm(LEGACY, config())
            .unwrap()
            .list()
            .is_empty()
    )
}

const P28: &[u8] = include_bytes!(
    "../../../verification/fixtures/contracts/protocol_28_compatibility_contract.wasm"
);
fn rust_registry() -> ContractEventRegistry {
    ContractEventRegistry::from_wasm(P28, config()).unwrap()
}
fn rust_event(index: usize) -> Event {
    let file: Value = serde_json::from_str(include_str!(
        "../../../verification/fixtures/events/protocol-28-events.json"
    ))
    .unwrap();
    assert_eq!(file["wasmSha256"], hex::encode(stellar_colibri::hash(P28)));
    let row = &file["events"][index];
    let decode = |name: &str| {
        wire::decode::<ScVal>(&hex::decode(row[name].as_str().unwrap()).unwrap()).unwrap()
    };
    event(
        values::vector_ref(&decode("topics")).unwrap().to_vec(),
        decode("data"),
    )
}
fn strict() -> ContractEventRegistry {
    ContractEventRegistry::from_wasm(
        P28,
        ContractEventOptions {
            data_fields: StructFields::Strict,
            ..config()
        },
    )
    .unwrap()
}

#[test]
fn sparse_update_wire() {
    let reg = rust_registry();
    let e = rust_event(0);
    let fields = reg
        .get("SparseUpdate")
        .unwrap()
        .from_event(&e)
        .unwrap()
        .fields;
    assert_eq!(json!(fields), json!({"a":null,"b":7}));
    assert_eq!(
        reg.get("DenseUpdate")
            .unwrap()
            .from_event(&e)
            .unwrap()
            .fields,
        fields
    );
    assert!(reg.parse(&e).unwrap_err().is(CEV_005));
    assert!(!strict().get("SparseUpdate").unwrap().is(&e))
}

#[test]
fn dense_update_wire() {
    let reg = rust_registry();
    let e = rust_event(1);
    let fields = reg
        .get("DenseUpdate")
        .unwrap()
        .from_event(&e)
        .unwrap()
        .fields;
    assert_eq!(json!(fields), json!({"a":null,"b":7}));
    assert_eq!(
        reg.get("SparseUpdate")
            .unwrap()
            .from_event(&e)
            .unwrap()
            .fields,
        fields
    );
    assert!(reg.parse(&e).unwrap_err().is(CEV_005));
    assert!(strict().get("DenseUpdate").unwrap().is(&e))
}

#[test]
fn transfer_wire_ambiguous() {
    let reg = rust_registry();
    let e = rust_event(2);
    let data = reg.get("MuxedTransfer").unwrap().from_event(&e).unwrap();
    assert_eq!(data.fields["amount"], 7);
    assert_eq!(data.get("to_muxed_id"), Some(&Value::Null));
    assert_eq!(data.scval_value, e.scval_value);
    assert!(reg.parse(&e).unwrap_err().is(CEV_005))
}

#[test]
fn muxed_without_id_wire_ambiguous() {
    let reg = rust_registry();
    let e = rust_event(3);
    let data = reg.get("MuxedTransfer").unwrap().from_event(&e).unwrap();
    assert_eq!(data.fields["amount"], 7);
    assert_eq!(data.get("to_muxed_id"), Some(&Value::Null));
    assert!(reg.parse(&e).unwrap_err().is(CEV_005))
}

#[test]
fn transfer_before_muxed_with_id() {
    let reg = rust_registry();
    let e = rust_event(4);
    let data = reg.get("MuxedTransfer").unwrap().from_event(&e).unwrap();
    assert_eq!(data.fields["amount"], 7);
    assert_eq!(data.get("to_muxed_id"), Some(&Value::Null));
    assert!(reg.parse(&e).unwrap_err().is(CEV_005))
}

#[test]
fn muxed_with_id_wire_ambiguous() {
    let reg = rust_registry();
    let e = rust_event(5);
    let data = reg.get("MuxedTransfer").unwrap().from_event(&e).unwrap();
    assert_eq!(data.fields["amount"], 7);
    assert_eq!(data.fields["to_muxed_id"], 42);
    assert_eq!(data.scval_value, e.scval_value);
    assert!(reg.parse(&e).unwrap_err().is(CEV_005))
}

#[test]
fn real_optional_struct_fields() {
    let spec = Spec::from_wasm(P28).unwrap();
    let args = spec
        .encode_arguments("echo", &json!({"state":{"b":7}}))
        .unwrap();
    let state = json!({"a":null,"b":7,"c":null});
    assert_eq!(spec.decode_result("echo", &args[0]).unwrap(), state);
    assert_eq!(
        spec.decode_result("echo", &rust_event(0).scval_value)
            .unwrap(),
        state
    )
}
fn transfer_with_mux(mux: ScVal) -> Event {
    let mut e = rust_event(2);
    e.scval_value = values::record([("amount", ScVal::from(7i128)), ("to_muxed_id", mux)]).unwrap();
    e
}

#[test]
fn void_muxed_id() {
    let e = transfer_with_mux(ScVal::Void);
    let reg = rust_registry();
    let output = reg.get("MuxedTransfer").unwrap().from_event(&e).unwrap();
    assert_eq!(output.get("to_muxed_id"), Some(&Value::Null));
    assert!(reg.parse(&e).unwrap_err().is(CEV_005))
}

#[test]
fn historical_string_is_sep41_only() {
    let e = transfer_with_mux(string("memo"));
    assert!(!rust_registry().get("MuxedTransfer").unwrap().is(&e));
    assert!(sep41::TransferEvent::is(&e))
}

#[test]
fn historical_hash_is_sep41_only() {
    let e = transfer_with_mux(values::bytes([0; 32]).unwrap());
    assert!(!rust_registry().get("MuxedTransfer").unwrap().is(&e));
    assert!(sep41::TransferEvent::is(&e))
}

#[test]
fn missing_amount() {
    let mut e = rust_event(2);
    e.scval_value = empty();
    assert!(!rust_registry().get("MuxedTransfer").unwrap().is(&e))
}

#[test]
fn wrong_amount() {
    let mut e = rust_event(2);
    e.scval_value = values::record([("amount", ScVal::U32(7))]).unwrap();
    assert!(!rust_registry().get("MuxedTransfer").unwrap().is(&e))
}

#[test]
fn strict_selects_transfer() {
    let reg = strict();
    let e = rust_event(2);
    let output = reg.parse(&e).unwrap().unwrap();
    assert_eq!(output.binding.name, "Transfer");
    assert!(!reg.get("MuxedTransfer").unwrap().is(&e))
}

#[test]
fn strict_selects_dense_mux() {
    let reg = strict();
    let e = transfer_with_mux(ScVal::Void);
    let output = reg.parse(&e).unwrap().unwrap();
    assert_eq!(output.binding.name, "MuxedTransfer");
    assert_eq!(output.get("to_muxed_id"), Some(&Value::Null))
}

#[test]
fn strict_rejects_equal_count_wrong_key() {
    let reg = strict();
    let mut e = rust_event(2);
    e.scval_value = values::record([("wrong", ScVal::from(7i128))]).unwrap();
    assert!(reg.parse(&e).unwrap().is_none())
}
#[derive(Debug, PartialEq)]
struct TypedUpdate {
    a: Option<u32>,
    b: u32,
}
impl DeclaredEvent for TypedUpdate {
    const NAME: &'static str = "SparseUpdate";
    fn from_fields(fields: &NativeEventFields<'_>) -> stellar_colibri::Result<Self> {
        Ok(Self {
            a: fields.get("a")?,
            b: fields.get("b")?,
        })
    }
}

#[test]
fn sparse_typed_fields_decode_using_abi_optional_rules() {
    let update = rust_registry()
        .try_decode_as::<TypedUpdate>(&rust_event(0))
        .unwrap();
    assert_eq!(update, Some(TypedUpdate { a: None, b: 7 }));
}

#[test]
fn typed_event_mismatch_can_be_ignored() {
    let mut e = rust_event(1);
    e.contract_id = Some(other());
    assert!(
        rust_registry()
            .try_decode_as::<TypedUpdate>(&e)
            .unwrap()
            .is_none()
    );
}

#[test]
fn absent_type_is_a_configuration_error() {
    assert!(
        evolution()
            .try_decode_as::<TypedUpdate>(&rust_event(0))
            .unwrap_err()
            .is(CEV_002)
    );
}

#[test]
fn raw_event_lookup_reports_unknown_field() {
    let registry = rust_registry();
    let event = rust_event(0);
    let fields = registry
        .get("SparseUpdate")
        .unwrap()
        .native_fields(&event)
        .unwrap();
    assert!(fields.get::<u32>("absent").unwrap_err().is(CEV_003));
}

#[test]
fn invalid_type_is_rejected_before_exposing_native_fields() {
    let e = sample(ScVal::Bool(true));
    let def = definition(Format::SingleValue);
    assert!(def.native_fields(&e).unwrap_err().is(CEV_003));
}
