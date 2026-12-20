use super::*;
use ScValType as T;
use Segment::{Any, Rest};
fn schema() -> EventSchema {
    EventSchema::new("update", SchemaField::new("count", T::U32))
        .topic(SchemaField::new("owner", T::Address))
        .topic(SchemaField::new("active", T::Bool))
}
fn single(kind: T) -> EventSchema {
    EventSchema::new("data", SchemaField::new("value", kind))
}
fn topic(kind: T) -> EventSchema {
    single(T::U32).topic(SchemaField::new("target", kind))
}
fn data(value: ScVal) -> Event {
    event(vec![symbol("data")], value)
}

#[test]
fn matches() {
    assert!(schema().is(&updated()))
}

#[test]
fn name_mismatch() {
    let mut e = updated();
    e.scval_topics[0] = symbol("add");
    assert!(!schema().is(&e))
}

#[test]
fn too_short() {
    let mut e = updated();
    e.scval_topics.pop();
    assert!(!schema().is(&e))
}

#[test]
fn topic_mismatch() {
    let mut e = updated();
    e.scval_topics[1] = ScVal::Bool(true);
    assert!(!schema().is(&e))
}

#[test]
fn value_mismatch() {
    let mut e = updated();
    e.scval_value = ScVal::I64(42);
    assert!(!schema().is(&e))
}

#[test]
fn typed() {
    let s = schema();
    let e = updated();
    let decoded = s.from_event(&e).unwrap();
    assert_eq!(decoded.id, e.id);
    assert_eq!(decoded.get_as::<u32>("count").unwrap(), 5)
}

#[test]
fn mismatch() {
    let e = schema().from_event(&data(ScVal::Void)).unwrap_err();
    assert!(e.is(EVT_005));
    assert_eq!(e.data().unwrap()["expectedTopicCount"], 3)
}

#[test]
fn try_matches() {
    let s = schema();
    let e = updated();
    assert_eq!(s.try_from_event(&e).unwrap().id, e.id)
}

#[test]
fn try_not_matched() {
    assert!(schema().try_from_event(&data(ScVal::Void)).is_none())
}

#[test]
fn get_topics() {
    let s = schema();
    let e = updated();
    let v = s.from_event(&e).unwrap();
    assert_eq!(v.get("owner").unwrap(), Parsed::Text(account().to_string()));
    assert!(v.get_as::<bool>("active").unwrap())
}

#[test]
fn get_value() {
    let s = schema();
    let e = updated();
    assert_eq!(
        s.from_event(&e).unwrap().get("count").unwrap(),
        Parsed::Integer(5.into())
    )
}

#[test]
fn wildcards() {
    assert_eq!(
        schema().to_topic_filter(&[]).unwrap(),
        [symbol("update").into(), Any, Any]
    )
}

#[test]
fn address_filter() {
    assert_eq!(
        schema().to_topic_filter(&[("owner", address())]).unwrap(),
        [symbol("update").into(), address().into(), Any]
    )
}

#[test]
fn bool_filter() {
    assert_eq!(
        schema()
            .to_topic_filter(&[("active", ScVal::Bool(false))])
            .unwrap(),
        [symbol("update").into(), Any, ScVal::Bool(false).into()]
    )
}

#[test]
fn all_filter() {
    assert_eq!(
        schema()
            .to_topic_filter(&[("active", ScVal::Bool(true)), ("owner", address())])
            .unwrap(),
        [
            symbol("update").into(),
            address().into(),
            ScVal::Bool(true).into()
        ]
    )
}

#[test]
fn big_integer() {
    assert!(single(T::I128).is(&data(ScVal::from(128i128))))
}

#[test]
fn rejects_small_integer() {
    assert!(!single(T::I128).is(&data(ScVal::U32(1))))
}

#[test]
fn bytes_value() {
    assert!(single(T::Bytes).is(&data(values::bytes([1, 2]).unwrap())))
}

#[test]
fn alternate_type() {
    let s = EventSchema::new("data", SchemaField::new("amount", T::I128).or(T::Map));
    assert!(s.is(&data(
        values::record([("amount", ScVal::from(1i128))]).unwrap()
    )));
    assert!(!s.is(&event(vec![symbol("data"), address()], ScVal::from(1i128))))
}

#[test]
fn parsed_string_alias() {
    assert!(single(T::String).is(&event(vec![string("data")], symbol("text"))))
}

#[test]
fn no_topics() {
    assert!(!single(T::Bool).is(&event(vec![], ScVal::Bool(true))))
}

#[test]
fn wrong_name() {
    assert!(!single(T::Bool).is(&event(vec![symbol("bool")], ScVal::Bool(true))))
}

#[test]
fn wrong_field() {
    assert!(!topic(T::Address).is(&event(vec![symbol("data"), ScVal::U32(0)], ScVal::U32(0))))
}

#[test]
fn wrong_data() {
    assert!(!single(T::Bool).is(&data(ScVal::U32(0))))
}

#[test]
fn bool_field() {
    assert!(topic(T::Bool).is(&event(
        vec![symbol("data"), ScVal::Bool(false)],
        ScVal::U32(0)
    )))
}

#[test]
fn wrong_bool() {
    assert!(!topic(T::Bool).is(&event(vec![symbol("data"), address()], ScVal::U32(0))))
}

#[test]
fn valid_bytes() {
    assert!(topic(T::Bytes).is(&event(
        vec![symbol("data"), values::bytes([1]).unwrap()],
        ScVal::U32(0)
    )))
}

#[test]
fn invalid_bytes() {
    assert!(!single(T::Bytes).is(&data(string("bytes"))))
}

#[test]
fn timepoint_and_u256() {
    assert!(
        EventSchema::new("data", SchemaField::new("v", T::U256))
            .topic(SchemaField::new("t", T::Timepoint))
            .is(&event(
                vec![symbol("data"), ScVal::Timepoint(TimePoint(1))],
                ScVal::U256(Default::default())
            ))
    )
}

#[test]
fn invalid_timepoint() {
    assert!(!single(T::Timepoint).is(&data(ScVal::Bool(false))))
}

#[test]
fn list() {
    assert!(single(T::Vec).is(&data(values::vector(vec![address()]).unwrap())))
}

#[test]
fn invalid_list() {
    assert!(!single(T::Vec).is(&data(ScVal::Void)))
}

#[test]
fn valid_map() {
    assert!(single(T::Map).is(&data(values::map([(ScVal::I32(1), address())]).unwrap())))
}

#[test]
fn invalid_map() {
    assert!(!single(T::Map).is(&data(ScVal::Bool(true))))
}

#[test]
fn get_raw_value() {
    let e = data(ScVal::U32(3));
    assert_eq!(
        single(T::U32)
            .from_event(&e)
            .unwrap()
            .get_raw("value")
            .unwrap(),
        &ScVal::U32(3)
    )
}

#[test]
fn get_raw_topic() {
    let e = updated();
    assert_eq!(
        schema().from_event(&e).unwrap().get_raw("owner").unwrap(),
        &address()
    )
}

#[test]
fn missing_field() {
    let e = updated();
    let err = schema().from_event(&e).unwrap().get("height").unwrap_err();
    assert!(err.is(EVT_004));
    assert_eq!(err.data().unwrap()["field"], "height")
}

#[test]
fn borrow_preserves_wire() {
    let e = updated();
    let s = schema();
    let v = s.from_event(&e).unwrap();
    assert!(std::ptr::eq(
        v.get_raw("owner").unwrap(),
        &e.scval_topics[1]
    ))
}

#[test]
fn rejects_unmatched() {
    assert!(
        schema()
            .from_event(&data(ScVal::U32(0)))
            .unwrap_err()
            .is(EVT_005)
    )
}

#[test]
fn try_valid() {
    let e = updated();
    assert_eq!(
        schema()
            .try_from_event(&e)
            .unwrap()
            .get_raw("active")
            .unwrap(),
        &ScVal::Bool(true)
    )
}

#[test]
fn try_invalid() {
    assert!(single(T::U32).try_from_event(&updated()).is_none())
}

#[test]
fn valid_response() {
    assert_eq!(
        schema()
            .from_event_response(response())
            .unwrap()
            .get("count")
            .unwrap(),
        Parsed::Integer(5.into())
    )
}

#[test]
fn wrong_response() {
    assert!(
        single(T::U32)
            .from_event_response(response())
            .unwrap_err()
            .is(EVT_005)
    )
}

#[test]
fn try_response() {
    assert_eq!(
        schema()
            .try_from_event_response(response())
            .unwrap()
            .unwrap()
            .id,
        updated().id
    )
}

#[test]
fn try_wrong_response() {
    assert!(
        single(T::U32)
            .try_from_event_response(response())
            .unwrap()
            .is_none()
    )
}

#[test]
fn malformed_response() {
    let r = EventResponse {
        id: "bad".into(),
        ..response()
    };
    assert!(schema().from_event_response(r).unwrap_err().is(EVT_002))
}

#[test]
fn name_only() {
    assert_eq!(
        single(T::U64).to_topic_filter(&[]).unwrap(),
        [Segment::Exact(symbol("data"))]
    )
}

#[test]
fn filter_address() {
    assert_eq!(
        topic(T::Address)
            .to_topic_filter(&[("target", address())])
            .unwrap()[1],
        address().into()
    )
}

#[test]
fn filter_bool() {
    assert_eq!(
        topic(T::Bool)
            .to_topic_filter(&[("target", ScVal::Bool(false))])
            .unwrap()[1],
        ScVal::Bool(false).into()
    )
}

#[test]
fn filter_symbol() {
    assert_eq!(
        topic(T::Symbol)
            .to_topic_filter(&[("target", symbol("fee"))])
            .unwrap()[1],
        symbol("fee").into()
    )
}

#[test]
fn filter_string() {
    assert_eq!(
        topic(T::String)
            .to_topic_filter(&[("target", string("fee"))])
            .unwrap()[1],
        string("fee").into()
    )
}

#[test]
fn filter_bytes() {
    let bytes = values::bytes([1, 2]).unwrap();
    assert_eq!(
        topic(T::Bytes)
            .to_topic_filter(&[("target", bytes.clone())])
            .unwrap()[1],
        bytes.into()
    )
}

#[test]
fn two_wildcards() {
    assert_eq!(schema().to_topic_filter(&[]).unwrap()[1..], [Any, Any])
}

#[test]
fn filter_u32() {
    assert_eq!(
        topic(T::U32)
            .to_topic_filter(&[("target", ScVal::U32(2))])
            .unwrap()[1],
        ScVal::U32(2).into()
    )
}

#[test]
fn filter_i32() {
    assert_eq!(
        topic(T::I32)
            .to_topic_filter(&[("target", ScVal::I32(-1))])
            .unwrap()[1],
        ScVal::I32(-1).into()
    )
}

#[test]
fn filter_unsupported() {
    assert!(
        topic(T::U64)
            .to_topic_filter(&[("target", ScVal::U64(2))])
            .unwrap_err()
            .is(EVT_006)
    )
}

#[test]
fn filter_composes() {
    let f = EventFilter::new().topic(schema().to_topic_filter(&[]).unwrap());
    assert!(f.to_raw_event_filter().unwrap()["topics"].is_array())
}

#[test]
fn specific_owner() {
    let f = EventFilter::new().topic(schema().to_topic_filter(&[("owner", address())]).unwrap());
    assert!(updated().matches(&[f]).unwrap())
}

#[test]
fn all_topics() {
    let f = EventFilter::new().topic(schema().to_topic_filter(&[]).unwrap());
    assert!(updated().matches(&[f]).unwrap())
}

#[test]
fn partial() {
    let f = EventFilter::new().topic(
        schema()
            .to_topic_filter(&[("active", ScVal::Bool(false))])
            .unwrap(),
    );
    assert!(!updated().matches(&[f]).unwrap())
}

#[test]
fn parsed_32_alias() {
    assert!(single(T::U32).is(&data(ScVal::I32(-1))))
}

#[test]
fn untyped_field() {
    assert!(EventSchema::new("data", SchemaField::any("v")).is(&data(ScVal::Void)))
}

#[test]
fn u64_field() {
    assert!(single(T::U64).is(&data(ScVal::U64(u64::MAX))))
}

#[test]
fn i64_field() {
    assert!(single(T::I64).is(&data(ScVal::I64(i64::MIN))))
}

#[test]
fn u128_field() {
    assert!(single(T::U128).is(&data(u128::MAX.to_scval().unwrap())))
}

#[test]
fn i128_field() {
    assert!(single(T::I128).is(&data(i128::MIN.to_scval().unwrap())))
}

#[test]
fn i256_field() {
    assert!(single(T::I256).is(&data(ScVal::I256(Default::default()))))
}

#[test]
fn duration_field() {
    assert!(single(T::Duration).is(&data(ScVal::Duration(Duration(20)))))
}

#[test]
fn mixed_key_map() {
    let e = data(values::map([(ScVal::U32(1), ScVal::Void)]).unwrap());
    assert!(
        single(T::Map)
            .from_event(&e)
            .unwrap()
            .get("value")
            .unwrap()
            .is_map()
    )
}

#[test]
fn string_record() {
    let e = data(values::record([("owner", address())]).unwrap());
    assert!(
        single(T::Map)
            .from_event(&e)
            .unwrap()
            .get("value")
            .unwrap()
            .is_record()
    )
}

#[test]
fn alternates_are_projection_only() {
    let s = single(T::U32)
        .topic(SchemaField::new("v", T::U32).or(T::Bool))
        .strict();
    assert!(s.is(&event(
        vec![symbol("data"), ScVal::Bool(true)],
        ScVal::U32(1)
    )));
    assert!(
        s.to_topic_filter(&[("v", ScVal::Bool(true))])
            .unwrap_err()
            .is(EVT_005)
    )
}

#[test]
fn strict_contract() {
    assert!(single(T::Address).strict().is(&data(contract())))
}

#[test]
fn strict_account() {
    assert!(single(T::Address).strict().is(&data(address())))
}

#[test]
fn strict_rejects_muxed() {
    assert!(
        !single(T::Address)
            .strict()
            .is(&data(ScVal::Address(ScAddress::MuxedAccount(
                Default::default()
            ))))
    )
}

#[test]
fn strict_name() {
    assert!(
        !single(T::Bool)
            .strict()
            .is(&event(vec![string("data")], ScVal::Bool(false)))
    )
}

#[test]
fn strict_width() {
    assert!(!single(T::U64).strict().is(&data(ScVal::I64(2))))
}

#[test]
fn invalid_name() {
    assert!(
        EventSchema::new("x".repeat(34), SchemaField::any("v"))
            .to_topic_filter(&[])
            .is_err()
    )
}

#[test]
fn prefix() {
    let s = single(T::U32).prefix();
    assert!(s.is(&event(vec![symbol("data"), address()], ScVal::U32(2))));
    assert_eq!(
        s.to_topic_filter(&[]).unwrap(),
        [symbol("data").into(), Rest]
    )
}

#[test]
fn too_many_filter_topics() {
    let s = schema()
        .topic(SchemaField::any("a"))
        .topic(SchemaField::any("b"));
    assert!(s.to_topic_filter(&[]).unwrap_err().is(EVF_003))
}
