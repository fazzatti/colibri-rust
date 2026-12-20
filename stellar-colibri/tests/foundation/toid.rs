use serde_json::json;
use stellar_colibri::{
    Sep35OperationId, Toid,
    toid::{Position, is_toid},
};

#[test]
fn permits_zero_and_signed_maximum() {
    assert!(is_toid("0"));
    assert!(is_toid("0000"));
    assert!(is_toid("9223372036854775807"));
}

#[test]
fn rejects_non_numeric() {
    assert!(!is_toid("12x"));
    assert!(!is_toid("+12"));
    assert!(!is_toid("１２"));
}

#[test]
fn rejects_negatives() {
    assert!(!is_toid("-1"));
}

#[test]
fn rejects_out_of_range() {
    assert!(!is_toid("9223372036854775808"));
}

#[test]
fn parsing_failure_is_false() {
    assert!(!is_toid(""));
    assert!(!is_toid("99999999999999999999999999999999999999999999"));
}

#[test]
fn creates_historical_id() {
    assert_eq!(Toid::new(1, 1, 1).unwrap().value(), 4294971392);
}

#[test]
fn pads_to_nineteen_digits() {
    let id = Toid::new(0, 1, 1).unwrap();
    assert_eq!(id.to_string(), "0000000000000004096");
    assert_eq!(json!(id), "0000000000000004096");
}

#[test]
fn rejects_large_ledgers() {
    assert_eq!(Toid::new(2147483648, 1, 1).unwrap_err().code, "TOID_001");
}

#[test]
fn rejects_reserved_or_excess_transaction_order() {
    assert_eq!(Toid::new(0, 0, 1).unwrap_err().code, "TOID_002");
    assert_eq!(
        Toid::new(0, 1 << 20, 1).unwrap_err().data().unwrap()["transactionOrder"],
        1048576
    );
}

#[test]
fn rejects_reserved_or_excess_operation() {
    assert_eq!(Toid::new(1, 1, 0).unwrap_err().code, "TOID_003");
    assert_eq!(Toid::new(1, 1, 4096).unwrap_err().code, "TOID_003");
}

#[test]
fn parses_historical_id() {
    let id: Toid = serde_json::from_value(json!("0000000004294971392")).unwrap();
    assert_eq!(
        id.position(),
        Position {
            ledger_sequence: 1,
            transaction_order: 1,
            operation_index: 1
        }
    );
}

#[test]
fn max_values_fit() {
    let id = Toid::new(i32::MAX as u32, 1048575, 4095).unwrap();
    assert_eq!(id.value(), 9223372036854775806);
    assert_eq!(
        Sep35OperationId::try_from(id).unwrap().value(),
        i64::MAX as u64
    );
}

#[test]
fn invalid_toid_has_metadata() {
    let error = "invalid".parse::<Toid>().unwrap_err();
    assert_eq!(error.code, "TOID_004");
    assert_eq!(error.data().unwrap()["toid"], "invalid");
}

#[test]
fn preserves_values() {
    let raw = Toid::new(500, 20, 5).unwrap().to_string();
    assert_eq!(
        raw.parse::<Toid>().unwrap().position(),
        Position {
            ledger_sequence: 500,
            transaction_order: 20,
            operation_index: 5
        }
    );
}

#[test]
fn sep35_maps_one_based_to_historical() {
    let id = Sep35OperationId::new(1, 1, 1).unwrap();
    assert_eq!(id.to_string(), "0000000004294971393");
    let historical = Toid::from(id);
    assert_eq!(historical.value() + 1, id.value());
    assert_eq!(id.position(), historical.position());
    assert_eq!(
        serde_json::from_value::<Sep35OperationId>(json!(id)).unwrap(),
        id
    );
}

#[test]
fn rejects_reserved_sep35_components() {
    assert_eq!(
        "1".parse::<Sep35OperationId>().unwrap_err().code,
        "TOID_004"
    );
    assert_eq!(
        "4096".parse::<Sep35OperationId>().unwrap_err().code,
        "TOID_004"
    );
    assert!("1.2".parse::<Sep35OperationId>().is_err());
}

#[test]
fn does_not_increment_past_reserved_historical_max() {
    let cursor = "9223372036854775807".parse::<Toid>().unwrap();
    assert_eq!(cursor.position().operation_index, 4096);
    assert_eq!(
        Sep35OperationId::try_from(cursor).unwrap_err().code,
        "TOID_003"
    );
}
#[test]
fn rejects_numeric_json_without_string_wrapper() {
    assert!(serde_json::from_value::<Toid>(json!(4096)).is_err());
    assert!(serde_json::from_value::<Sep35OperationId>(json!(4097)).is_err());
}
