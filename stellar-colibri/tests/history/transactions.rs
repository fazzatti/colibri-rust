use super::*;
fn fee_bump() -> TransactionEnvelope {
    tx::wrap_fee_bump(&envelope(), payer(), 200).unwrap()
}

#[test]
fn index() {
    assert_eq!(first().index, 0)
}

#[test]
fn has_envelope() {
    assert!(first().has_envelope())
}

#[test]
fn hash() {
    let t = first();
    assert_eq!(
        hex::encode(transaction_hash(t.to_envelope().unwrap(), MAINNET).unwrap()),
        t.hash()
    )
}

#[test]
fn success() {
    let rows = C.transactions().unwrap();
    assert!(rows.iter().any(|t| t.successful()));
    assert!(rows.iter().any(|t| !t.successful()))
}

#[test]
fn code() {
    assert_eq!(
        first().result_code(),
        first().result.result.result.discriminant()
    )
}

#[test]
fn source() {
    let row = detached();
    let env = envelope();
    let t = LedgerTransaction::from_meta_with_envelope(&C, &row, &env, 2).unwrap();
    assert_eq!(t.source_account().unwrap(), user().into())
}

#[test]
fn fee() {
    let t = first();
    assert_eq!(t.fee(), t.result.result.fee_charged);
    assert!(t.fee() > 0)
}

#[test]
fn sequence() {
    let row = detached();
    let env = envelope();
    let t = LedgerTransaction::from_meta_with_envelope(&A, &row, &env, 0).unwrap();
    assert_eq!(t.sequence().unwrap(), 41)
}

#[test]
fn operations() {
    let t = first();
    assert_eq!(
        t.operation_count().unwrap(),
        t.operations().unwrap().count()
    );
    assert_eq!(
        t.operation_count().unwrap(),
        tx::operations(t.to_envelope().unwrap()).len()
    )
}

#[test]
fn attached_v0() {
    assert!(A.transactions().unwrap().iter().all(|t| t.has_envelope()))
}

#[test]
fn attached_v1() {
    assert!(B.transactions().unwrap().iter().all(|t| t.has_envelope()))
}

#[test]
fn attached_v2() {
    assert!(D.transactions().unwrap().iter().all(|t| t.has_envelope()))
}

#[test]
fn absent_source() {
    let row = detached();
    let t = LedgerTransaction::from_meta(&C, &row, 0).unwrap();
    assert!(t.source_account().unwrap_err().is(LDP_008))
}

#[test]
fn absent_sequence() {
    let row = detached();
    let t = LedgerTransaction::from_meta(&C, &row, 0).unwrap();
    assert!(t.sequence().unwrap_err().is(LDP_008))
}

#[test]
fn absent_operations() {
    let row = detached();
    let t = LedgerTransaction::from_meta(&C, &row, 0).unwrap();
    assert!(t.operation_count().unwrap_err().is(LDP_008))
}

#[test]
fn absent_json() {
    let row = detached();
    let t = LedgerTransaction::from_meta(&C, &row, 0).unwrap();
    assert!(t.to_json().unwrap_err().is(LDP_008))
}

#[test]
fn legacy() {
    let row = detached();
    let mut old = TransactionV0Envelope::default();
    old.tx.seq_num = SequenceNumber(42);
    old.tx.source_account_ed25519 = Uint256([9; 32]);
    old.tx.operations = vec![operation(OperationBody::Inflation)]
        .try_into()
        .unwrap();
    let env = TransactionEnvelope::TxV0(old);
    let t = LedgerTransaction::from_meta_with_envelope(&A, &row, &env, 0).unwrap();
    assert_eq!(t.sequence().unwrap(), 42);
    assert_eq!(t.operation_count().unwrap(), 1);
    assert_eq!(
        t.source_account().unwrap(),
        MuxedAccount::Ed25519(Uint256([9; 32]))
    );
    assert_eq!(t.fee_source().unwrap(), t.source_account().unwrap())
}

#[test]
fn modern() {
    let row = detached();
    let env = envelope();
    let t = LedgerTransaction::from_meta_with_envelope(&A, &row, &env, 0).unwrap();
    assert_eq!(t.sequence().unwrap(), 41);
    assert_eq!(t.operation_count().unwrap(), 1);
    assert_eq!(t.source_account().unwrap(), user().into());
    assert_eq!(t.fee_source().unwrap(), user().into())
}

#[test]
fn bump() {
    let row = detached();
    let env = fee_bump();
    let t = LedgerTransaction::from_meta_with_envelope(&A, &row, &env, 0).unwrap();
    assert_eq!(t.sequence().unwrap(), 41);
    assert_eq!(t.operation_count().unwrap(), 1);
    assert_eq!(t.source_account().unwrap(), user().into());
    assert_eq!(t.fee_source().unwrap(), payer().into());
    assert_eq!(
        t.get_operation(0)
            .unwrap()
            .unwrap()
            .source_account()
            .unwrap(),
        user().into()
    )
}

#[test]
fn unsupported_envelope() {
    assert!(
        parser::decode_envelope(&42i32.to_be_bytes())
            .unwrap_err()
            .is(LDP_009)
    )
}

#[test]
fn negative_position() {
    assert!(
        LedgerTransaction::from_meta_with_envelope(&A, &detached(), &envelope(), -1)
            .unwrap_err()
            .is(LDP_005)
    )
}

#[test]
fn parent_ledger() {
    assert!(std::ptr::eq(first().parent_ledger(), &*A))
}

#[test]
fn index_lookup() {
    let t = first();
    assert_eq!(t.get_operation(0).unwrap().unwrap().index, 0);
    assert!(
        t.get_operation(t.operation_count().unwrap())
            .unwrap()
            .is_none()
    )
}

#[test]
fn transaction_json() {
    let row = detached();
    let env = fee_bump();
    let t = LedgerTransaction::from_meta_with_envelope(&A, &row, &env, 3).unwrap();
    assert_eq!(
        t.to_json().unwrap(),
        json!({"index":3,"hash":"01".repeat(32),"successful":true,"resultCode":"txSuccess","sourceAccount":user().to_string(),"feeSource":payer().to_string(),"fee":"333","sequence":"41","operationCount":1})
    )
}

#[test]
fn fee_charged() {
    let row = detached();
    assert_eq!(
        LedgerTransaction::from_meta(&A, &row, 0).unwrap().fee(),
        333
    )
}

#[test]
fn confirmed_fee_payer() {
    let t = C
        .transactions()
        .unwrap()
        .into_iter()
        .find(|t| tx::is_fee_bump(t.to_envelope().unwrap()))
        .unwrap();
    let TransactionEnvelope::TxFeeBump(e) = t.to_envelope().unwrap() else {
        panic!()
    };
    assert_eq!(t.source_account().unwrap(), tx::inner(e).tx.source_account);
    assert_eq!(t.fee_source().unwrap(), e.tx.fee_source);
    let op = t.get_operation(0).unwrap().unwrap();
    let inner = &tx::inner(e).tx;
    assert_eq!(
        op.source_account().unwrap(),
        inner.operations[0]
            .source_account
            .clone()
            .unwrap_or_else(|| inner.source_account.clone())
    );
    let bytes = wire::encode(t.to_envelope().unwrap()).unwrap();
    assert_eq!(
        parser::decode_envelope(&bytes).unwrap(),
        *t.to_envelope().unwrap()
    )
}

#[test]
fn missing_fee_source() {
    let row = detached();
    let t = LedgerTransaction::from_meta(&C, &row, 0).unwrap();
    assert!(t.fee_source().unwrap_err().is(LDP_011))
}

#[test]
fn missing_envelope() {
    let row = detached();
    let t = LedgerTransaction::from_meta(&C, &row, 0).unwrap();
    assert!(t.to_envelope().unwrap_err().is(LDP_012))
}

#[test]
fn incomplete_envelope() {
    assert!(parser::decode_envelope(&[0]).unwrap_err().is(LDP_013))
}

#[test]
fn truncated_payload() {
    assert!(
        parser::decode_envelope(&2i32.to_be_bytes())
            .unwrap_err()
            .is(LDP_013)
    )
}

#[test]
fn unknown_envelope_cannot_supply_a_sequence() {
    let bytes = 99_i32.to_be_bytes();
    let error = parser::decode_envelope(&bytes).unwrap_err();
    assert!(error.is(LDP_009));
    assert_eq!(error.data().unwrap()["version"], 99)
}

#[test]
fn unknown_envelope_cannot_hide_operations() {
    let mut bytes = wire::encode(&envelope()).unwrap();
    bytes[..4].copy_from_slice(&99_i32.to_be_bytes());
    assert!(parser::decode_envelope(&bytes).unwrap_err().is(LDP_009))
}
