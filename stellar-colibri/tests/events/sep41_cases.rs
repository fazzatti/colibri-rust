use super::*;
use Segment::{Any, Rest};
use sep41::*;
fn transfer(value: ScVal) -> Event {
    event(vec![symbol("transfer"), address(), contract()], value)
}
fn approve(value: ScVal) -> Event {
    event(vec![symbol("approve"), address(), contract()], value)
}
fn mint(value: ScVal) -> Event {
    event(vec![symbol("mint"), address()], value)
}
fn burn(value: ScVal) -> Event {
    event(vec![symbol("burn"), address()], value)
}
fn clawback(value: ScVal) -> Event {
    event(vec![symbol("clawback"), address()], value)
}
fn extra() -> ScVal {
    values::record([("amount", amount()), ("x", ScVal::Bool(true))]).unwrap()
}
fn map_with_mux(id: ScVal) -> ScVal {
    values::record([("amount", amount()), ("to_muxed_id", id)]).unwrap()
}

#[test]
fn approve_schema() {
    let s = ApproveEvent::schema();
    assert_eq!(s.name, "approve");
    assert_eq!(s.topics.len(), 2);
    assert!(s.prefix);
    assert!(s.wire_types);
    assert_eq!(s.value.alternate_types, [ScValType::Map])
}

#[test]
fn approve_valid() {
    assert!(ApproveEvent::is(&approve(approval())))
}

#[test]
fn approve_wrong_name() {
    assert!(!ApproveEvent::is(&transfer(amount())))
}

#[test]
fn approve_missing_topic() {
    assert!(!ApproveEvent::is(&event(
        vec![symbol("approve"), address()],
        approval()
    )))
}

#[test]
fn approve_wrong_value() {
    assert!(!ApproveEvent::is(&approve(amount())))
}

#[test]
fn approve_fields() {
    let v = ApproveEvent::from_event(&approve(approval())).unwrap();
    assert_eq!(v.amount, 1_000_000);
    assert_eq!(v.live_until_ledger, 550);
    assert_eq!(v.spender, ScAddress::Contract(id()));
    assert_eq!(v.from, ScAddress::Account(account()))
}

#[test]
fn approve_error() {
    assert!(
        ApproveEvent::from_event(&mint(amount()))
            .unwrap_err()
            .is(EVT_005)
    )
}

#[test]
fn try_approve() {
    assert!(ApproveEvent::try_from_event(&approve(approval())).is_some())
}

#[test]
fn try_approve_wrong_name() {
    assert!(ApproveEvent::try_from_event(&burn(amount())).is_none())
}

#[test]
fn approve_owner_account() {
    let v = ApproveEvent::from_event(&approve(approval())).unwrap();
    assert!(v.from.is_account());
    assert!(v.spender.is_contract())
}

#[test]
fn approve_owner_contract() {
    let v = ApproveEvent::from_event(&event(
        vec![symbol("approve"), contract(), address()],
        approval(),
    ))
    .unwrap();
    assert!(v.from.is_contract());
    assert!(v.spender.is_account())
}

#[test]
fn approve_filter() {
    assert_eq!(
        ApproveEvent::to_topic_filter(&[]).unwrap(),
        [symbol("approve").into(), Any, Any, Rest]
    )
}

#[test]
fn approve_from_filter() {
    assert_eq!(
        ApproveEvent::to_topic_filter(&[("from", address())]).unwrap(),
        [symbol("approve").into(), address().into(), Any, Rest]
    )
}

#[test]
fn approve_spender_filter() {
    assert_eq!(
        ApproveEvent::to_topic_filter(&[("spender", contract())]).unwrap(),
        [symbol("approve").into(), Any, contract().into(), Rest]
    )
}

#[test]
fn approve_both_filter() {
    assert_eq!(
        ApproveEvent::to_topic_filter(&[("from", address()), ("spender", contract())]).unwrap(),
        [
            symbol("approve").into(),
            address().into(),
            contract().into(),
            Rest
        ]
    )
}

#[test]
fn burn_schema() {
    let s = BurnEvent::schema();
    assert_eq!(s.name, "burn");
    assert_eq!(s.topics[0].name, "from");
    assert_eq!(s.value.primary, Some(ScValType::I128))
}

#[test]
fn burn_valid() {
    assert!(BurnEvent::is(&burn(amount())))
}

#[test]
fn burn_wrong_name() {
    assert!(!BurnEvent::is(&transfer(amount())))
}

#[test]
fn burn_with_extension_topic() {
    assert!(BurnEvent::is(&event(
        vec![symbol("burn"), address(), symbol("reason")],
        amount()
    )))
}

#[test]
fn burn_wrong_from() {
    assert!(!BurnEvent::is(&event(
        vec![symbol("burn"), string("somebody")],
        amount()
    )))
}

#[test]
fn burn_wrong_amount() {
    assert!(!BurnEvent::is(&burn(ScVal::I64(5))))
}

#[test]
fn burn_fields() {
    let v = BurnEvent::from_event(&burn(amount())).unwrap();
    assert_eq!(v.amount, 1_000_000);
    assert_eq!(v.from, ScAddress::Account(account()))
}

#[test]
fn burn_error() {
    assert!(
        BurnEvent::from_event(&transfer(amount()))
            .unwrap_err()
            .is(EVT_005)
    )
}

#[test]
fn try_burn() {
    assert!(BurnEvent::try_from_event(&burn(amount())).is_some())
}

#[test]
fn try_burn_wrong_name() {
    assert!(BurnEvent::try_from_event(&clawback(amount())).is_none())
}

#[test]
fn burn_from_account() {
    assert!(
        BurnEvent::from_event(&burn(amount()))
            .unwrap()
            .from
            .is_account()
    )
}

#[test]
fn burn_from_contract() {
    assert!(
        BurnEvent::from_event(&event(vec![symbol("burn"), contract()], amount()))
            .unwrap()
            .from
            .is_contract()
    )
}

#[test]
fn burn_filter() {
    assert_eq!(
        BurnEvent::to_topic_filter(&[]).unwrap(),
        [symbol("burn").into(), Any, Rest]
    )
}

#[test]
fn burn_from_filter() {
    assert_eq!(
        BurnEvent::to_topic_filter(&[("from", address())]).unwrap(),
        [symbol("burn").into(), address().into(), Rest]
    )
}

#[test]
fn clawback_schema() {
    let s = ClawbackEvent::schema();
    assert_eq!(s.name, "clawback");
    assert_eq!(s.topics[0].name, "from");
    assert!(s.prefix)
}

#[test]
fn clawback_valid() {
    assert!(ClawbackEvent::is(&clawback(amount())))
}

#[test]
fn clawback_wrong_name() {
    assert!(!ClawbackEvent::is(&burn(amount())))
}

#[test]
fn clawback_with_extra_topic() {
    assert!(ClawbackEvent::is(&event(
        vec![symbol("clawback"), address(), symbol("other")],
        amount()
    )))
}

#[test]
fn clawback_requires_address() {
    assert!(!ClawbackEvent::is(&event(
        vec![symbol("clawback"), ScVal::Bool(true)],
        amount()
    )))
}

#[test]
fn clawback_rejects_string() {
    assert!(!ClawbackEvent::is(&clawback(string("1"))))
}

#[test]
fn clawback_fields() {
    let v = ClawbackEvent::from_event(&clawback(amount())).unwrap();
    assert_eq!(v.from, ScAddress::Account(account()));
    assert_eq!(v.amount, 1_000_000)
}

#[test]
fn clawback_error() {
    assert!(
        ClawbackEvent::from_event(&transfer(amount()))
            .unwrap_err()
            .is(EVT_005)
    )
}

#[test]
fn try_clawback() {
    assert!(ClawbackEvent::try_from_event(&clawback(amount())).is_some())
}

#[test]
fn try_clawback_wrong_name() {
    assert!(ClawbackEvent::try_from_event(&burn(amount())).is_none())
}

#[test]
fn clawback_from_account() {
    assert!(
        ClawbackEvent::from_event(&clawback(amount()))
            .unwrap()
            .from
            .is_account()
    )
}

#[test]
fn clawback_from_contract() {
    assert!(
        ClawbackEvent::from_event(&event(vec![symbol("clawback"), contract()], amount()))
            .unwrap()
            .from
            .is_contract()
    )
}

#[test]
fn clawback_filter() {
    assert_eq!(
        ClawbackEvent::to_topic_filter(&[]).unwrap(),
        [symbol("clawback").into(), Any, Rest]
    )
}

#[test]
fn clawback_from_filter() {
    assert_eq!(
        ClawbackEvent::to_topic_filter(&[("from", address())]).unwrap(),
        [symbol("clawback").into(), address().into(), Rest]
    )
}

#[test]
fn version() {
    assert_eq!(sep41::VERSION, "0.5.2")
}

#[test]
fn approval_vector() {
    let v = ApproveEvent::from_event(&approve(approval())).unwrap();
    assert!(v.extensions().is_empty());
    assert_eq!((v.amount, v.live_until_ledger), (1_000_000, 550))
}

#[test]
fn approval_map() {
    let data = values::record([
        ("amount", ScVal::from(200i128)),
        ("live_until_ledger", ScVal::U32(600)),
        ("reference", string("invoice-42")),
    ])
    .unwrap();
    let v = ApproveEvent::from_event(&approve(data)).unwrap();
    assert_eq!((v.amount, v.live_until_ledger), (200, 600));
    assert_eq!(v.extensions().len(), 1);
    assert_eq!(v.extensions()["reference"], string("invoice-42"))
}

#[test]
fn approval_short_vector() {
    assert!(!ApproveEvent::is(&approve(
        values::vector(vec![amount()]).unwrap()
    )))
}

#[test]
fn approval_long_vector() {
    assert!(!ApproveEvent::is(&approve(
        values::vector(vec![amount(), ScVal::U32(1), ScVal::Bool(true)]).unwrap()
    )))
}

#[test]
fn approval_wrong_vector_amount() {
    assert!(!ApproveEvent::is(&approve(
        values::vector(vec![ScVal::U32(5), ScVal::U32(1)]).unwrap()
    )))
}

#[test]
fn approval_wrong_vector_ledger() {
    assert!(!ApproveEvent::is(&approve(
        values::vector(vec![amount(), ScVal::U64(1)]).unwrap()
    )))
}

#[test]
fn approval_missing_ledger() {
    assert!(!ApproveEvent::is(&approve(amount_map())))
}

#[test]
fn approval_wrong_map_amount() {
    assert!(!ApproveEvent::is(&approve(
        values::record([
            ("amount", ScVal::U32(1)),
            ("live_until_ledger", ScVal::U32(2))
        ])
        .unwrap()
    )))
}

#[test]
fn approval_wrong_map_ledger() {
    assert!(!ApproveEvent::is(&approve(
        values::record([("amount", amount()), ("live_until_ledger", ScVal::U64(2))]).unwrap()
    )))
}

#[test]
fn transfer_map() {
    assert_eq!(
        TransferEvent::from_event(&transfer(amount_map()))
            .unwrap()
            .amount,
        1_000_000
    )
}

#[test]
fn mint_map() {
    assert_eq!(
        MintEvent::from_event(&mint(amount_map())).unwrap().amount,
        1_000_000
    )
}

#[test]
fn burn_map() {
    assert_eq!(
        BurnEvent::from_event(&burn(amount_map())).unwrap().amount,
        1_000_000
    )
}

#[test]
fn clawback_map() {
    assert_eq!(
        ClawbackEvent::from_event(&clawback(amount_map()))
            .unwrap()
            .amount,
        1_000_000
    )
}

#[test]
fn void_id() {
    assert!(
        TransferEvent::from_event(&transfer(map_with_mux(ScVal::Void)))
            .unwrap()
            .to_muxed_id
            .is_none()
    )
}

#[test]
fn integer_id() {
    assert_eq!(
        TransferEvent::from_event(&transfer(map_with_mux(ScVal::U64(u64::MAX))))
            .unwrap()
            .to_muxed_id,
        Some(EventMuxedId::Id(u64::MAX))
    )
}

#[test]
fn text_id() {
    assert_eq!(
        TransferEvent::from_event(&transfer(map_with_mux(string("memo"))))
            .unwrap()
            .to_muxed_id,
        Some(EventMuxedId::Text("memo".into()))
    )
}

#[test]
fn hash_id() {
    assert_eq!(
        TransferEvent::from_event(&transfer(map_with_mux(values::bytes([7; 32]).unwrap())))
            .unwrap()
            .to_muxed_id,
        Some(EventMuxedId::Hash([7; 32]))
    )
}

#[test]
fn missing_id() {
    assert!(
        TransferEvent::from_event(&transfer(amount_map()))
            .unwrap()
            .to_muxed_id
            .is_none()
    )
}

#[test]
fn wrong_amount_width() {
    assert!(!TransferEvent::is(&transfer(
        values::record([("amount", ScVal::I64(1))]).unwrap()
    )))
}

#[test]
fn wrong_muxed_type() {
    assert!(!TransferEvent::is(&transfer(map_with_mux(ScVal::Bool(
        true
    )))))
}

#[test]
fn short_hash() {
    assert!(!TransferEvent::is(&transfer(map_with_mux(
        values::bytes([1; 31]).unwrap()
    ))))
}

#[test]
fn invalid_string_key() {
    assert!(!TransferEvent::is(&transfer(
        values::map([(string("amount"), amount())]).unwrap()
    )))
}

#[test]
fn unknown_symbol_key() {
    let v = BurnEvent::from_event(&burn(extra())).unwrap();
    assert_eq!(v.extensions()["x"], ScVal::Bool(true))
}

#[test]
fn reserved_value() {
    assert!(!TransferEvent::is(&transfer(
        ScVal::LedgerKeyContractInstance
    )))
}

#[test]
fn absent_map() {
    assert!(!TransferEvent::is(&transfer(ScVal::Map(None))))
}

#[test]
fn extension_decode() {
    let data = values::record([("amount", amount()), ("reference", string("invoice-42"))]).unwrap();
    let e = TransferEvent::from_event(&transfer(data)).unwrap();
    let receipt = e
        .decode_extensions(|v| String::from_scval(&v["reference"]))
        .unwrap();
    assert_eq!(receipt, "invoice-42")
}

#[test]
fn transfer_extension_error() {
    let event = TransferEvent::from_event(&transfer(extra())).unwrap();
    let err = event
        .decode_extensions(|v| String::from_scval(&v["x"]))
        .unwrap_err();
    assert!(err.is(EVT_009));
    assert_eq!(
        err.data().unwrap(),
        &json!({"eventName":"transfer","extensionKeys":["x"]})
    );
    assert!(std::error::Error::source(&err).is_some())
}

#[test]
fn approve_extension_error() {
    let data = values::record([
        ("amount", amount()),
        ("live_until_ledger", ScVal::U32(10)),
        ("x", ScVal::Bool(true)),
    ])
    .unwrap();
    let e = ApproveEvent::from_event(&approve(data)).unwrap();
    let err = e
        .decode_extensions(|v| String::from_scval(&v["x"]))
        .unwrap_err();
    assert!(err.is(EVT_010));
    assert_eq!(
        err.data().unwrap(),
        &json!({"eventName":"approve","extensionKeys":["x"]})
    )
}

#[test]
fn burn_extension_error() {
    let e = BurnEvent::from_event(&burn(extra())).unwrap();
    let err = e
        .decode_extensions(|v| String::from_scval(&v["x"]))
        .unwrap_err();
    assert!(err.is(EVT_011));
    assert_eq!(
        err.data().unwrap(),
        &json!({"eventName":"burn","extensionKeys":["x"]})
    )
}

#[test]
fn mint_extension_error() {
    let e = MintEvent::from_event(&mint(extra())).unwrap();
    let err = e
        .decode_extensions(|v| String::from_scval(&v["x"]))
        .unwrap_err();
    assert!(err.is(EVT_012));
    assert_eq!(
        err.data().unwrap(),
        &json!({"eventName":"mint","extensionKeys":["x"]})
    )
}

#[test]
fn clawback_extension_error() {
    let e = ClawbackEvent::from_event(&clawback(extra())).unwrap();
    let err = e
        .decode_extensions(|v| String::from_scval(&v["x"]))
        .unwrap_err();
    assert!(err.is(EVT_013));
    assert_eq!(
        err.data().unwrap(),
        &json!({"eventName":"clawback","extensionKeys":["x"]})
    )
}

#[test]
fn mint_schema() {
    let s = MintEvent::schema();
    assert_eq!(s.name, "mint");
    assert_eq!(s.topics[0].name, "to");
    assert!(s.wire_types)
}

#[test]
fn simple_mint() {
    assert!(MintEvent::is(&mint(amount())))
}

#[test]
fn muxed_mint() {
    assert!(MintEvent::is(&mint(mixed())))
}

#[test]
fn mint_wrong_name() {
    assert!(!MintEvent::is(&transfer(amount())))
}

#[test]
fn mint_extra_topics() {
    assert!(MintEvent::is(&event(
        vec![symbol("mint"), address(), address(), ScVal::Void],
        amount()
    )))
}

#[test]
fn mint_same_count_other_event() {
    assert!(!MintEvent::is(&burn(amount())))
}

#[test]
fn mint_invalid_to() {
    assert!(!MintEvent::is(&event(
        vec![symbol("mint"), ScVal::I32(1)],
        amount()
    )))
}

#[test]
fn mint_invalid_data() {
    assert!(!MintEvent::is(&mint(ScVal::Void)))
}

#[test]
fn mint_fields() {
    let v = MintEvent::from_event(&mint(amount())).unwrap();
    assert_eq!(v.amount, 1_000_000);
    assert_eq!(v.to, ScAddress::Account(account()))
}

#[test]
fn mint_non_matching() {
    assert!(
        MintEvent::from_event(&burn(amount()))
            .unwrap_err()
            .is(EVT_005)
    )
}

#[test]
fn mint_to_account() {
    assert!(
        MintEvent::from_event(&mint(amount()))
            .unwrap()
            .to
            .is_account()
    )
}

#[test]
fn mint_to_contract() {
    assert!(
        MintEvent::from_event(&event(vec![symbol("mint"), contract()], amount()))
            .unwrap()
            .to
            .is_contract()
    )
}

#[test]
fn mint_simple_has_no_id() {
    assert!(
        MintEvent::from_event(&mint(amount()))
            .unwrap()
            .to_muxed_id
            .is_none()
    )
}

#[test]
fn mint_muxed_fields() {
    let v = MintEvent::from_event(&mint(mixed())).unwrap();
    assert_eq!(v.amount, 1_000_000);
    assert_eq!(v.to_muxed_id, Some(EventMuxedId::Id(42)));
    assert!(v.extensions().is_empty())
}

#[test]
fn mint_bad_fields() {
    assert!(
        MintEvent::from_event(&mint(map_with_mux(ScVal::I64(42))))
            .unwrap_err()
            .is(EVT_007)
    )
}

#[test]
fn mint_filter() {
    assert_eq!(
        MintEvent::to_topic_filter(&[]).unwrap(),
        [symbol("mint").into(), Any, Rest]
    )
}

#[test]
fn mint_to_filter() {
    assert_eq!(
        MintEvent::to_topic_filter(&[("to", address())]).unwrap(),
        [symbol("mint").into(), address().into(), Rest]
    )
}

#[test]
fn mint_muxed_data() {
    assert!(is_event_muxed_data(mint(mixed()).scval_value()))
}

#[test]
fn mint_no_id_record() {
    assert!(is_event_muxed_data(mint(amount_map()).scval_value()))
}

#[test]
fn mint_not_muxed() {
    assert!(!is_event_muxed_data(mint(amount()).scval_value()))
}

#[test]
fn mint_array() {
    assert!(!is_event_muxed_data(mint(approval()).scval_value()))
}

#[test]
fn transfer_schema() {
    let s = TransferEvent::schema();
    assert_eq!(s.name, "transfer");
    assert_eq!(s.topics.len(), 2);
    assert!(s.wire_types);
    assert!(s.prefix)
}

#[test]
fn transfer_valid() {
    assert!(TransferEvent::is(&transfer(amount())))
}

#[test]
fn transfer_wrong_name() {
    assert!(!TransferEvent::is(&mint(amount())))
}

#[test]
fn transfer_too_short() {
    assert!(!TransferEvent::is(&event(
        vec![symbol("transfer"), address()],
        amount()
    )))
}

#[test]
fn transfer_wrong_discriminator() {
    assert!(!TransferEvent::is(&event(
        vec![symbol("mint"), address(), contract()],
        amount()
    )))
}

#[test]
fn transfer_strict_topic() {
    assert!(!TransferEvent::is(&event(
        vec![
            symbol("transfer"),
            string(&account().to_string()),
            contract()
        ],
        amount()
    )))
}

#[test]
fn transfer_muxed() {
    assert!(TransferEvent::is(&transfer(mixed())))
}

#[test]
fn transfer_invalid_from() {
    assert!(!TransferEvent::is(&event(
        vec![symbol("transfer"), ScVal::U32(1), contract()],
        amount()
    )))
}

#[test]
fn transfer_invalid_to() {
    assert!(!TransferEvent::is(&event(
        vec![symbol("transfer"), address(), ScVal::Bool(false)],
        amount()
    )))
}

#[test]
fn transfer_invalid_amount() {
    assert!(!TransferEvent::is(&transfer(ScVal::U64(1))))
}

#[test]
fn transfer_fields() {
    let v = TransferEvent::from_event(&transfer(amount())).unwrap();
    assert_eq!(v.amount, 1_000_000);
    assert_eq!(v.from, ScAddress::Account(account()));
    assert_eq!(v.to, ScAddress::Contract(id()))
}

#[test]
fn transfer_error() {
    assert!(
        TransferEvent::from_event(&approve(approval()))
            .unwrap_err()
            .is(EVT_005)
    )
}

#[test]
fn try_transfer() {
    assert!(TransferEvent::try_from_event(&transfer(amount())).is_some())
}

#[test]
fn try_transfer_wrong_name() {
    assert!(TransferEvent::try_from_event(&mint(amount())).is_none())
}

#[test]
fn transfer_owner_account() {
    let v = TransferEvent::from_event(&transfer(amount())).unwrap();
    assert!(v.from.is_account());
    assert!(v.to.is_contract())
}

#[test]
fn transfer_owner_contract() {
    let v = TransferEvent::from_event(&event(
        vec![symbol("transfer"), contract(), address()],
        amount(),
    ))
    .unwrap();
    assert!(v.from.is_contract());
    assert!(v.to.is_account())
}

#[test]
fn transfer_no_id() {
    assert!(
        TransferEvent::from_event(&transfer(amount()))
            .unwrap()
            .to_muxed_id
            .is_none()
    )
}

#[test]
fn transfer_muxed_fields() {
    let v = TransferEvent::from_event(&transfer(mixed())).unwrap();
    assert_eq!(v.amount, 1_000_000);
    assert_eq!(v.to_muxed_id, Some(EventMuxedId::Id(42)));
    assert!(v.extensions().is_empty())
}

#[test]
fn transfer_bad_data() {
    assert!(
        TransferEvent::from_event(&transfer(extra_without_amount()))
            .unwrap_err()
            .is(EVT_007)
    )
}
fn extra_without_amount() -> ScVal {
    values::record([("note", string("unrelated"))]).unwrap()
}

#[test]
fn transfer_filter() {
    assert_eq!(
        TransferEvent::to_topic_filter(&[]).unwrap(),
        [symbol("transfer").into(), Any, Any, Rest]
    )
}

#[test]
fn transfer_from_filter() {
    assert_eq!(
        TransferEvent::to_topic_filter(&[("from", address())]).unwrap(),
        [symbol("transfer").into(), address().into(), Any, Rest]
    )
}

#[test]
fn transfer_to_filter() {
    assert_eq!(
        TransferEvent::to_topic_filter(&[("to", contract())]).unwrap(),
        [symbol("transfer").into(), Any, contract().into(), Rest]
    )
}

#[test]
fn transfer_both_filter() {
    assert_eq!(
        TransferEvent::to_topic_filter(&[("from", address()), ("to", contract())]).unwrap(),
        [
            symbol("transfer").into(),
            address().into(),
            contract().into(),
            Rest
        ]
    )
}

#[test]
fn transfer_muxed_record() {
    assert!(is_event_muxed_data(transfer(mixed()).scval_value()))
}

#[test]
fn transfer_only_amount() {
    assert!(is_event_muxed_data(transfer(amount_map()).scval_value()))
}

#[test]
fn transfer_simple_scalar() {
    assert!(!is_event_muxed_data(transfer(amount()).scval_value()))
}

#[test]
fn transfer_list() {
    assert!(!is_event_muxed_data(transfer(approval()).scval_value()))
}

#[test]
fn four_concrete_and_rest() {
    let filter = EventFilter::new().topic(vec![
        symbol("transfer").into(),
        address().into(),
        contract().into(),
        symbol("extra").into(),
        Rest,
    ]);
    let e = event(
        vec![
            symbol("transfer"),
            address(),
            contract(),
            symbol("extra"),
            amount(),
            amount(),
        ],
        amount(),
    );
    assert!(e.matches(std::slice::from_ref(&filter)).unwrap());
    assert_eq!(
        filter.to_raw_event_filter().unwrap()["topics"][0]
            .as_array()
            .unwrap()
            .len(),
        5
    )
}

#[test]
fn empty_pattern_invalid_on_both_paths() {
    let filter = EventFilter::new().topic(vec![]);
    assert!(filter.to_raw_event_filter().unwrap_err().is(EVF_003));
    assert!(
        filter
            .matches_topics(&transfer(amount()).scval_topics)
            .unwrap_err()
            .is(EVF_003)
    )
}

#[test]
fn premature_rest_invalid_on_both_paths() {
    let filter = EventFilter::new().topic(vec![Rest, Any]);
    assert!(filter.to_raw_event_filter().unwrap_err().is(EVF_003));
    assert!(
        filter
            .matches_topics(&transfer(amount()).scval_topics)
            .unwrap_err()
            .is(EVF_003)
    )
}

#[test]
fn repeated_rest_invalid_on_both_paths() {
    let filter = EventFilter::new().topic(vec![Rest, Rest]);
    assert!(filter.to_raw_event_filter().unwrap_err().is(EVF_003));
    assert!(
        filter
            .matches_topics(&transfer(amount()).scval_topics)
            .unwrap_err()
            .is(EVF_003)
    )
}

#[test]
fn excess_constraints_invalid_on_both_paths() {
    let filter = EventFilter::new().topic(vec![Any; 5]);
    assert!(filter.to_raw_event_filter().unwrap_err().is(EVF_003));
    assert!(
        filter
            .matches_topics(&transfer(amount()).scval_topics)
            .unwrap_err()
            .is(EVF_003)
    )
}
fn exact_template() -> EventSchema {
    EventSchema::new("transfer", SchemaField::new("amount", ScValType::I128))
        .topic(SchemaField::new("from", ScValType::Address))
        .topic(SchemaField::new("to", ScValType::Address))
}

#[test]
fn prefix_opt_in() {
    let e = event(
        vec![
            symbol("transfer"),
            address(),
            contract(),
            amount(),
            amount(),
        ],
        amount(),
    );
    let exact = exact_template();
    let prefix = exact_template().strict().prefix();
    assert!(!exact.is(&e));
    assert!(prefix.is(&e));
    assert_eq!(exact.to_topic_filter(&[]).unwrap().len(), 3);
    assert_eq!(prefix.to_topic_filter(&[]).unwrap().last(), Some(&Rest))
}

#[test]
fn wire_types_opt_in() {
    let e = transfer(ScVal::U64(7));
    assert!(exact_template().is(&e));
    assert!(!exact_template().strict().prefix().is(&e))
}

#[test]
fn transfer_extensions_survive_rpc_filter() {
    let e = event(
        vec![
            symbol("transfer"),
            address(),
            contract(),
            symbol("extra"),
            amount(),
        ],
        amount_map(),
    );
    assert_eq!(TransferEvent::try_from_event(&e).unwrap().amount, 1_000_000);
    assert_eq!(TransferEvent::from_event(&e).unwrap().amount, 1_000_000);
    let filter = EventFilter::new().topic(TransferEvent::to_topic_filter(&[]).unwrap());
    assert!(filter.matches_topics(&e.scval_topics).unwrap());
    assert_eq!(filter.to_raw_event_filter().unwrap()["topics"][0][3], "**")
}

#[test]
fn unsigned_scalar_transfer() {
    assert!(!TransferEvent::is(&transfer(ScVal::U64(7))))
}

#[test]
fn unsigned_map_transfer() {
    assert!(!TransferEvent::is(&transfer(
        values::record([("amount", ScVal::U64(7))]).unwrap()
    )))
}

#[test]
fn signed_muxed_field() {
    assert!(!TransferEvent::is(&transfer(map_with_mux(ScVal::I64(-1)))))
}

#[test]
fn short_historical_bytes() {
    assert!(!TransferEvent::is(&transfer(map_with_mux(
        values::bytes([0; 31]).unwrap()
    ))))
}

#[test]
fn wrong_transfer_topic_arm() {
    assert!(!TransferEvent::is(&event(
        vec![string("transfer"), address(), address()],
        amount()
    )))
}

#[test]
fn wrong_transfer_address_arm() {
    assert!(!TransferEvent::is(&event(
        vec![
            symbol("transfer"),
            string(&account().to_string()),
            address()
        ],
        amount()
    )))
}

#[test]
fn i32_vector_expiration() {
    let e = approve(values::vector(vec![amount(), ScVal::I32(7)]).unwrap());
    assert!(!ApproveEvent::is(&e));
    assert!(ApproveEvent::try_from_event(&e).is_none());
    assert!(ApproveEvent::from_event(&e).is_err())
}

#[test]
fn i32_record_expiration() {
    let e = approve(
        values::record([("amount", amount()), ("live_until_ledger", ScVal::I32(7))]).unwrap(),
    );
    assert!(!ApproveEvent::is(&e));
    assert!(ApproveEvent::try_from_event(&e).is_none());
    assert!(ApproveEvent::from_event(&e).is_err())
}

#[test]
fn u64_vector_expiration() {
    let e = approve(values::vector(vec![amount(), ScVal::U64(7)]).unwrap());
    assert!(!ApproveEvent::is(&e));
    assert!(ApproveEvent::try_from_event(&e).is_none());
    assert!(ApproveEvent::from_event(&e).is_err())
}

#[test]
fn u64_record_expiration() {
    let e = approve(
        values::record([("amount", amount()), ("live_until_ledger", ScVal::U64(7))]).unwrap(),
    );
    assert!(!ApproveEvent::is(&e));
    assert!(ApproveEvent::try_from_event(&e).is_none());
    assert!(ApproveEvent::from_event(&e).is_err())
}

#[test]
fn transfer_without_mux() {
    assert!(TransferEvent::is(&transfer(amount_map())))
}

#[test]
fn transfer_void_mux() {
    assert!(TransferEvent::is(&transfer(map_with_mux(ScVal::Void))))
}

#[test]
fn transfer_numeric_mux() {
    assert!(TransferEvent::is(&transfer(map_with_mux(ScVal::U64(1)))))
}

#[test]
fn transfer_text_mux() {
    assert!(TransferEvent::is(&transfer(map_with_mux(string("memo")))))
}

#[test]
fn transfer_hash_mux() {
    assert!(TransferEvent::is(&transfer(map_with_mux(
        values::bytes([0; 32]).unwrap()
    ))))
}
