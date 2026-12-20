use super::*;
const FIRST: &str = "0000000000000004096-0000000000";
const LAST: &str = "9223372036854775807-9999999999";

#[test]
fn valid() {
    assert!(is_event_id("0000000042949677056-0000000042"))
}

#[test]
fn minimum() {
    assert!(is_event_id("0000000000000000000-0000000000"))
}

#[test]
fn maximum() {
    assert!(is_event_id(LAST))
}

#[test]
fn empty() {
    assert!(!is_event_id(""))
}

#[test]
fn missing_dash() {
    assert!(!is_event_id("00000000000000040960000000000"))
}

#[test]
fn short_toid() {
    assert!(!is_event_id("001-0000000000"))
}

#[test]
fn short_index() {
    assert!(!is_event_id("0000000000000004096-001"))
}

#[test]
fn alpha_toid() {
    assert!(!is_event_id("000000000000000409a-0000000000"))
}

#[test]
fn alpha_suffix() {
    assert!(!is_event_id("0000000000000004096-000000000b"))
}

#[test]
fn signed() {
    assert!(!is_event_id("-0000000000000004096-0000000000"))
}

#[test]
fn toid_overflow() {
    assert!(!is_event_id("9223372036854775808-0000000000"))
}

#[test]
fn extra_dash() {
    assert!(!is_event_id("0000000000000004096-0000-00000"))
}

#[test]
fn create() {
    let toid = Toid::new(10, 1, 1).unwrap();
    let id = EventId::new(toid, 43).unwrap();
    assert_eq!(id.toid(), toid);
    assert_eq!(id.to_string(), "0000000042949677056-0000000042");
}

#[test]
fn first_suffix() {
    assert_eq!(
        EventId::new(Toid::new(0, 1, 1).unwrap(), 1)
            .unwrap()
            .to_string(),
        FIRST
    )
}

#[test]
fn maximum_ordinal() {
    assert_eq!(
        EventId::from_parts(0, 1, 1, 9_999_999_999)
            .unwrap()
            .event_index(),
        9_999_999_998
    )
}

#[test]
fn pad_toid() {
    assert_eq!(
        EventId::new("17".parse().unwrap(), 1).unwrap().to_string(),
        "0000000000000000017-0000000000"
    )
}

#[test]
fn pad_suffix() {
    assert!(
        EventId::from_parts(1, 1, 1, 201)
            .unwrap()
            .to_string()
            .ends_with("-0000000200")
    )
}

#[test]
fn ordinals_are_one_based() {
    assert_eq!(EventId::from_parts(1, 1, 1, 2).unwrap().event_index(), 1)
}

#[test]
fn zero() {
    assert!(
        EventId::new(Toid::new(1, 1, 1).unwrap(), 0)
            .unwrap_err()
            .is(EVI_001)
    )
}

#[test]
fn negative() {
    assert!(
        EventId::new(Toid::new(1, 1, 1).unwrap(), -1)
            .unwrap_err()
            .is(EVI_001)
    )
}

#[test]
fn overflow() {
    assert!(
        EventId::new(Toid::new(1, 1, 1).unwrap(), 10_000_000_000)
            .unwrap_err()
            .is(EVI_001)
    )
}

#[test]
fn components() {
    assert_eq!(
        EventId::from_parts(10, 1, 1, 43).unwrap().to_string(),
        "0000000042949677056-0000000042"
    )
}

#[test]
fn consistent() {
    assert_eq!(
        EventId::new(Toid::new(44, 5, 8).unwrap(), 2).unwrap(),
        EventId::from_parts(44, 5, 8, 2).unwrap()
    )
}

#[test]
fn distinct_ledgers() {
    assert!(EventId::from_parts(1, 1, 1, 1).unwrap() < EventId::from_parts(2, 1, 1, 1).unwrap())
}

#[test]
fn distinct_transactions() {
    assert!(EventId::from_parts(1, 1, 1, 1).unwrap() < EventId::from_parts(1, 2, 1, 1).unwrap())
}

#[test]
fn distinct_operations() {
    assert!(EventId::from_parts(1, 1, 1, 1).unwrap() < EventId::from_parts(1, 1, 2, 1).unwrap())
}

#[test]
fn distinct_event_indices() {
    assert!(EventId::from_parts(1, 1, 1, 1).unwrap() < EventId::from_parts(1, 1, 1, 2).unwrap())
}

#[test]
fn ledger_zero() {
    assert_eq!(
        EventId::from_parts(0, 1, 1, 1)
            .unwrap()
            .position()
            .ledger_sequence,
        0
    )
}

#[test]
fn ceiling() {
    assert_eq!(
        EventId::from_parts(i32::MAX as u32, 0xfffff, 0xfff, 9_999_999_999)
            .unwrap()
            .to_string(),
        "9223372036854775806-9999999998"
    )
}

#[test]
fn invalid_ledger() {
    assert!(
        EventId::from_parts(u32::MAX, 1, 1, 1)
            .unwrap_err()
            .is(TOID_001)
    )
}

#[test]
fn invalid_transaction() {
    assert!(EventId::from_parts(1, 0, 1, 1).unwrap_err().is(TOID_002))
}

#[test]
fn invalid_operation() {
    assert!(EventId::from_parts(1, 1, 0, 1).unwrap_err().is(TOID_003))
}

#[test]
fn invalid_event() {
    assert!(EventId::from_parts(1, 1, 1, 0).unwrap_err().is(EVI_001))
}

#[test]
fn parse() {
    let id = "0000000042949677056-0000000042".parse::<EventId>().unwrap();
    let p = id.position();
    assert_eq!(
        (
            p.ledger_sequence,
            p.transaction_order,
            p.operation_index,
            id.event_index()
        ),
        (10, 1, 1, 42)
    )
}

#[test]
fn suffix() {
    assert_eq!(
        "0000000000000004096-0102030405"
            .parse::<EventId>()
            .unwrap()
            .event_index(),
        102_030_405
    )
}

#[test]
fn parse_large() {
    assert_eq!(
        LAST.parse::<EventId>().unwrap().event_index(),
        9_999_999_999
    )
}

#[test]
fn parse_minimum() {
    assert_eq!(
        FIRST.parse::<EventId>().unwrap().position().operation_index,
        1
    )
}

#[test]
fn parse_empty() {
    assert!("".parse::<EventId>().unwrap_err().is(EVI_002))
}

#[test]
fn parse_malformed() {
    assert!("nope".parse::<EventId>().unwrap_err().is(EVI_002))
}

#[test]
fn parse_wrong_format() {
    assert!("0-1".parse::<EventId>().unwrap_err().is(EVI_002))
}

#[test]
fn parse_invalid_toid() {
    assert!(
        "9999999999999999999-0000000000"
            .parse::<EventId>()
            .unwrap_err()
            .is(EVI_002)
    )
}

#[test]
fn stable_roundtrip() {
    let e = EventId::from_parts(123456, 123, 17, 4).unwrap();
    assert_eq!(e.to_string().parse::<EventId>().unwrap(), e)
}

#[test]
fn json_roundtrip() {
    let v = FIRST.parse::<EventId>().unwrap();
    assert_eq!(json!(v), json!(FIRST));
    assert_eq!(serde_json::from_value::<EventId>(json!(v)).unwrap(), v)
}

#[test]
fn non_text_json() {
    assert!(serde_json::from_value::<EventId>(json!(7)).is_err())
}

#[test]
fn malformed_json_text() {
    assert!(serde_json::from_value::<EventId>(json!("x")).is_err())
}
