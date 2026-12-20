use super::*;
use FeeStage::*;
use TransactionFee::*;

#[test]
fn parse_fee_modes() {
    assert_eq!(
        TransactionFee::from_json(&json!({"base":"4"}), Build).unwrap(),
        Base(4)
    );
    assert_eq!(
        TransactionFee::from_json(&json!({"inclusion":"131"}), Build).unwrap(),
        Inclusion(131)
    );
    assert_eq!(
        TransactionFee::from_json(&json!({"max":"431"}), Build).unwrap(),
        Max(431)
    );
}

#[test]
fn reject_ambiguous_fee() {
    assert!(
        TransactionFee::from_json(&json!({"base":"4","max":"8"}), Build)
            .unwrap_err()
            .is(BTX_012)
    );
    assert!(
        TransactionFee::from_json(&json!(null), Build)
            .unwrap_err()
            .is(BTX_012)
    );
}

#[test]
fn wrong_fee_amount_mode_retained() {
    assert!(
        TransactionFee::from_json(&json!({"max":42}), Build)
            .unwrap_err()
            .is(BTX_014)
    );
    assert!(
        TransactionFee::from_json(&json!({"inclusion":"-40"}), Build)
            .unwrap_err()
            .is(BTX_013)
    );
}

#[test]
fn fee_components() {
    let envelope = fixture("assembled");
    assert_eq!(resource_fee(&envelope), 34390);
    assert_eq!(inclusion_fee(&envelope), 15610);
    assert_eq!(total_fee(&envelope), 50000);
}

#[test]
fn exact_fee_copy() {
    let original = fixture("classic");
    let changed = with_fee(&original, 222);
    assert_eq!(total_fee(&original), 205);
    assert_eq!(total_fee(&changed), 222);
    assert_eq!(with_fee(&changed, 205), original);
}

#[test]
fn preserves_v0_signatures() {
    let original = v0();
    let modified = with_fee(&original, 123);
    assert_eq!(total_fee(&modified), 123);
    assert_eq!(resource_fee(&modified), 0);
    assert_eq!(with_fee(&modified, 100), original);
    assert_eq!(stellar_colibri::signer::signatures(&modified).len(), 1);
}

#[test]
fn timeout_as_seconds() {
    let e = classic().timeout(30).build_at(77).unwrap();
    assert_eq!(timeout_seconds(&e, 78), Some(29));
    assert_eq!(timeout_seconds(&e, 108), Some(-1));
}

#[test]
fn timeout_as_milliseconds() {
    assert_eq!(timeout_millis(&fixture("conditioned"), 177), Some(23000));
}

#[test]
fn no_timeout() {
    assert!(timeout_seconds(&classic().timeout(0).build().unwrap(), 123).is_none());
    assert!(timeout_seconds(&TransactionEnvelope::Tx(Default::default()), 0).is_none());
    assert!(timeout_seconds(&v0(), 0).is_none());
}

#[test]
fn inner_timeout() {
    let inner = classic().timeout(11).build_at(9).unwrap();
    let bump = wrap_fee_bump(&inner, second(), 100).unwrap();
    assert_eq!(timeout_seconds(&bump, 14), Some(6));
}

#[test]
fn invalid_envelope_never_reaches_timeout() {
    assert!(
        wire::from_base64::<TransactionEnvelope>("!")
            .unwrap_err()
            .is(HLP_XDR_09)
    );
}

#[test]
fn operation_extraction() {
    assert_eq!(operations(&base()), [invoke_op()]);
    assert_eq!(operations(&v0()), [classic_op()]);
}

#[test]
fn all_operations() {
    assert_eq!(
        operations(&fixture("classic")),
        [classic_op(), classic_op()]
    );
    assert_eq!(operations(&fixture("bump")), [classic_op(), classic_op()]);
}

#[test]
fn invalid_envelope_never_reaches_operations() {
    assert!(
        wire::decode::<TransactionEnvelope>([0xff; 8])
            .unwrap_err()
            .is(HLP_XDR_09)
    );
}

#[test]
fn operation_name() {
    assert_eq!(
        operation_types(&base()),
        [OperationType::InvokeHostFunction]
    );
}

#[test]
fn operation_names_in_order() {
    let e = classic()
        .operation(Operation {
            source_account: None,
            body: OperationBody::EndSponsoringFutureReserves,
        })
        .build()
        .unwrap();
    assert_eq!(
        operation_types(&e),
        [
            OperationType::SetOptions,
            OperationType::EndSponsoringFutureReserves
        ]
    );
}

#[test]
fn recognizes_valid_public_key() {
    assert_eq!(id().to_string().parse::<AccountId>().unwrap(), id());
}

#[test]
fn rejects_bad_public_key() {
    assert!("GAAAAA".parse::<AccountId>().is_err());
}

#[test]
fn recognizes_muxed_strkey() {
    assert_eq!(mux().to_string().parse::<MuxedAccount>().unwrap(), mux());
}

#[test]
fn rejects_bad_muxed_address() {
    assert!("MAAAAA".parse::<MuxedAccount>().is_err());
}

#[test]
fn ordinary_envelope() {
    assert!(is_transaction(&base()));
    assert!(is_transaction(&v0()));
}

#[test]
fn fee_bump_not_an_ordinary_envelope() {
    assert!(!is_transaction(&fixture("bump")));
}

#[test]
fn recognizes_fee_bump() {
    assert!(is_fee_bump(&fixture("bump")));
}

#[test]
fn rejects_non_bump() {
    assert!(!is_fee_bump(&base()));
}

#[test]
fn native_threshold_bounds() {
    assert!(u8::try_from(255_i32).is_ok());
    assert!(u8::try_from(0_i32).is_ok());
}

#[test]
fn invalid_threshold_bounds() {
    assert!(u8::try_from(256_i32).is_err());
    assert!(u8::try_from(-1_i32).is_err());
}

#[test]
fn recognizes_invoke_function() {
    assert!(is_smart_contract(&base(), false));
}

#[test]
fn excludes_classic() {
    assert!(!is_smart_contract(&classic().build().unwrap(), false));
}

#[test]
fn excludes_multiple_invoke_functions() {
    assert!(!is_smart_contract(
        &call().operation(invoke_op()).build().unwrap(),
        false
    ));
}

#[test]
fn excludes_empty_envelope() {
    assert!(!is_smart_contract(
        &TransactionEnvelope::Tx(Default::default()),
        false
    ));
}

#[test]
fn excludes_fee_bump_by_default() {
    assert!(!is_smart_contract(&fixture("bumpInvoke"), false));
}

#[test]
fn inspects_inner_on_request() {
    assert!(is_smart_contract(&fixture("bumpInvoke"), true));
}

#[test]
fn malformed_wire_input() {
    assert!(wire::from_base64::<TransactionEnvelope>("AAAA////").is_err());
}

#[test]
fn source_accounts() {
    assert_eq!(source(&v0()), MuxedAccount::from(id()));
    assert_eq!(source(&fixture("bump")), MuxedAccount::from(second()));
}

#[test]
fn too_long_memo() {
    assert!(text_memo(&"a".repeat(29)).is_err());
}
#[test]
fn soroban_operation_set_is_explicit() {
    assert_eq!(
        SMART_CONTRACT_OPERATIONS,
        [
            OperationType::InvokeHostFunction,
            OperationType::ExtendFootprintTtl,
            OperationType::RestoreFootprint
        ]
    );
}

#[test]
fn no_limit_does_not_add_the_current_time() {
    let tx = classic().timeout(NO_LIMIT).build().unwrap();
    assert_eq!(time_bounds(&tx).unwrap().max_time, TimePoint(0));
}
