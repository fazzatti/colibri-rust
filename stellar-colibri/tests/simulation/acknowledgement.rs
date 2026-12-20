use serde_json::json;
use stellar_colibri::processes::SendTransactionStatus;

#[test]
fn pending_acknowledgement_can_be_polled() {
    assert_eq!(
        SendTransactionStatus::from_response(&json!({"status":"PENDING"})),
        Some(SendTransactionStatus::Pending)
    );
}

#[test]
fn already_submitted_is_a_duplicate() {
    assert_eq!(
        SendTransactionStatus::from_response(&json!({"status":"DUPLICATE"})),
        Some(SendTransactionStatus::Duplicate)
    );
}

#[test]
fn try_again_later_preserves_underscores() {
    assert_eq!(
        serde_json::to_value(SendTransactionStatus::TryAgainLater).unwrap(),
        "TRY_AGAIN_LATER"
    );
}

#[test]
fn error_acknowledgements_are_not_polled() {
    assert_eq!(
        SendTransactionStatus::from_response(&json!({"status":"ERROR"})),
        Some(SendTransactionStatus::Error)
    );
}

#[test]
fn success_is_only_valid_for_a_final_transaction() {
    assert_eq!(
        SendTransactionStatus::from_response(&json!({"status":"SUCCESS"})),
        None
    );
}

#[test]
fn empty_response_has_no_acknowledgement() {
    assert_eq!(SendTransactionStatus::from_response(&json!({})), None);
}
