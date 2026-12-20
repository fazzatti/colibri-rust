use super::*;

#[test]
fn create() {
    let e = updated();
    assert_eq!(e.event_type, EventType::Contract);
    assert_eq!(e.ledger, 4001);
    assert_eq!(e.transaction_index, 3);
    assert_eq!(e.operation_index, 1);
    assert_eq!(e.contract_id, Some(id()));
    assert_eq!(e.in_successful_contract_call, Some(true))
}

#[test]
fn no_contract() {
    let e = Event {
        contract_id: None,
        ..updated()
    };
    assert!(e.contract_id.is_none())
}

#[test]
fn invalid_contract() {
    let r = EventResponse {
        contract_id: Some("invalid".into()),
        ..response()
    };
    let e = Event::from_event_response(r).unwrap_err();
    assert!(e.is(EVT_001));
    assert_eq!(e.data().unwrap()["contractId"], "invalid")
}

#[test]
fn invalid_id() {
    let r = EventResponse {
        id: "42".into(),
        ..response()
    };
    assert!(Event::from_event_response(r).unwrap_err().is(EVT_002))
}

#[test]
fn parse_topics() {
    assert_eq!(
        updated().topics(),
        vec![
            Parsed::Text("update".into()),
            Parsed::Text(account().to_string()),
            Parsed::Bool(true)
        ]
    )
}

#[test]
fn base64_xdr() {
    let raw = response();
    assert_eq!(Event::from_event_response(raw).unwrap(), updated())
}

#[test]
fn raw_xdr() {
    let v = address();
    let bytes = wire::encode(&v).unwrap();
    let e = event(vec![wire::decode(&bytes).unwrap()], ScVal::Void);
    assert_eq!(e.scval_topics(), &[v]);
    assert_eq!(e.scval_value(), &ScVal::Void)
}

#[test]
fn parse_value() {
    assert_eq!(updated().value(), Parsed::Integer(5.into()))
}

#[test]
fn map_value() {
    let data = values::record([("amount", ScVal::from(10i128))]).unwrap();
    let e = event(vec![], data);
    assert_eq!(e.value().get("amount"), Some(&Parsed::Integer(10.into())))
}

#[test]
fn contract_response() {
    let raw = serde_json::to_value(response()).unwrap();
    assert_eq!(raw["type"], "contract");
    assert_eq!(Event::from_json(raw).unwrap().contract_id, Some(id()));
}

#[test]
fn system_response() {
    let r = EventResponse {
        event_type: "system".into(),
        ..response()
    };
    assert_eq!(
        Event::from_event_response(r).unwrap().event_type,
        EventType::System
    )
}

#[test]
fn unknown_response() {
    let r = EventResponse {
        event_type: "other".into(),
        ..response()
    };
    assert!(Event::from_event_response(r).unwrap_err().is(EVT_003))
}

#[test]
fn account_as_contract() {
    let r = EventResponse {
        contract_id: Some(account().to_string()),
        ..response()
    };
    assert!(Event::from_event_response(r).unwrap_err().is(EVT_001))
}

#[test]
fn absent_id() {
    let r = EventResponse {
        contract_id: None,
        ..response()
    };
    assert_eq!(Event::from_event_response(r).unwrap().contract_id, None)
}

#[test]
fn invalid_topic() {
    let r = EventResponse {
        topic: vec!["!".into()],
        ..response()
    };
    assert!(Event::from_event_response(r).unwrap_err().is(HLP_XDR_09))
}

#[test]
fn invalid_value() {
    let r = EventResponse {
        value: "!".into(),
        ..response()
    };
    assert!(Event::from_event_response(r).unwrap_err().is(HLP_XDR_09))
}

#[test]
fn empty_contract_events() {
    assert_eq!(parse_events::<ContractEvent>(Some(&[])), Some(vec![]))
}

#[test]
fn contract_events() {
    let e = payload(vec![symbol("payment")], ScVal::Bool(true));
    let v = parse_events(Some(&[e])).unwrap();
    assert_eq!(v[0].topics, [Parsed::Text("payment".into())]);
    assert_eq!(v[0].data, Parsed::Bool(true));
    assert!(v[0].in_successful_contract_call.is_none())
}

#[test]
fn diagnostic_events() {
    let e = DiagnosticEvent {
        in_successful_contract_call: false,
        event: payload(vec![symbol("payment")], ScVal::Void),
    };
    let v = parse_events(Some(&[e])).unwrap();
    assert_eq!(v[0].in_successful_contract_call, Some(false));
    assert_eq!(v[0].data, Parsed::Null)
}

#[test]
fn absent() {
    assert_eq!(parse_events::<ContractEvent>(None), None)
}

#[test]
fn absent_diagnostics() {
    assert!(parse_events::<DiagnosticEvent>(None).is_none())
}
