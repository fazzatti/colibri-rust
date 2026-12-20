use super::*;

#[test]
fn min_time_inclusive() {
    let proof =
        verify_sep10_challenge(&wire10(), &Sep10Verification { now: 90, ..input() }).unwrap();
    assert_eq!(proof.time_bounds(), &time_bounds());
    assert_eq!(proof.network_passphrase(), TESTNET);
    assert_eq!(proof.account(), &user().public_key().into());
    assert_eq!(proof.to_xdr(), wire10())
}

#[test]
fn max_time_inclusive() {
    assert!(
        verify_sep10_challenge(
            &wire10(),
            &Sep10Verification {
                now: 110,
                ..input()
            }
        )
        .is_ok()
    )
}

#[test]
fn extension_with_implicit_server() {
    let raw = challenge(tx(vec![lead(), web(), manage("extra", b"value", None)]));
    assert!(verify_sep10_challenge(&raw, &input()).is_ok())
}

#[test]
fn web_domain_implicit_source() {
    let raw = challenge(tx(vec![
        lead(),
        manage("web_auth_domain", AUTH.as_bytes(), None),
    ]));
    assert!(!has_sep10_client_domain_operation(&raw).unwrap());
    assert!(verify_sep10_challenge(&raw, &input()).is_ok())
}

#[test]
fn bound_memo_and_domain() {
    let mut body = tx(vec![lead(), web(), domain_op()]);
    body.memo = Memo::Id(42);
    let mut params = joined();
    params.request.memo = Some(42);
    let raw = challenge(body);
    assert!(has_sep10_client_domain_operation(&raw).unwrap());
    let proof = verify_sep10_challenge(&raw, &params).unwrap();
    assert_eq!(proof.memo(), Some(42));
    assert_eq!(proof.client_domain(), Some(DOMAIN));
    assert_eq!(
        proof.client_domain_account(),
        Some(&domain_signer().public_key())
    );
}

#[test]
fn muxed_identity() {
    let mut input = input();
    input.request.account = muxed_account(&user().public_key(), 777);
    let mut op = lead();
    op.source_account = Some(input.request.account.clone());
    let raw = challenge(tx(vec![op, web()]));
    let proof = verify_sep10_challenge(&raw, &input).unwrap();
    assert_eq!(proof.account(), &input.request.account)
}

#[test]
fn muxed_with_memo() {
    let mut input = input();
    input.request.account = muxed_account(&user().public_key(), 777);
    input.request.memo = Some(4);
    assert!(
        verify_sep10_challenge(&wire10(), &input)
            .unwrap_err()
            .is(WEBAUTH_OPTION_MISMATCH)
    )
}

#[test]
fn bad_xdr() {
    assert!(
        verify_sep10_challenge("bad", &input())
            .unwrap_err()
            .is(SEP10_CHAL_INVALID_XDR)
    )
}

#[test]
fn sequence_nonzero() {
    let raw = challenge(Transaction {
        seq_num: SequenceNumber(1),
        ..ordinary()
    });
    assert!(
        verify_sep10_challenge(&raw, &input())
            .unwrap_err()
            .is(SEP10_CHAL_INVALID_SEQUENCE)
    )
}

#[test]
fn wrong_source() {
    let raw = challenge(Transaction {
        source_account: user().public_key().into(),
        ..ordinary()
    });
    assert!(
        verify_sep10_challenge(&raw, &input())
            .unwrap_err()
            .is(SEP10_CHAL_INVALID_SERVER_ACCOUNT)
    )
}

#[test]
fn missing_time_bounds() {
    let raw = challenge(Transaction {
        cond: Preconditions::None,
        ..ordinary()
    });
    assert!(
        verify_sep10_challenge(&raw, &input())
            .unwrap_err()
            .is(SEP10_CHAL_TIMEBOUNDS_MISSING)
    )
}

#[test]
fn infinite_time_bounds() {
    let raw = challenge(Transaction {
        cond: Preconditions::Time(TimeBounds {
            max_time: TimePoint(0),
            ..time_bounds()
        }),
        ..ordinary()
    });
    assert!(
        verify_sep10_challenge(&raw, &input())
            .unwrap_err()
            .is(SEP10_CHAL_TIMEBOUNDS_INFINITE)
    )
}

#[test]
fn early() {
    assert!(
        verify_sep10_challenge(&wire10(), &Sep10Verification { now: 89, ..input() })
            .unwrap_err()
            .is(SEP10_CHAL_NOT_YET_VALID)
    )
}

#[test]
fn late() {
    assert!(
        verify_sep10_challenge(
            &wire10(),
            &Sep10Verification {
                now: 111,
                ..input()
            }
        )
        .unwrap_err()
        .is(SEP10_CHAL_EXPIRED)
    )
}

#[test]
fn empty_operations() {
    assert!(
        verify_sep10_challenge(&challenge(tx(vec![])), &input())
            .unwrap_err()
            .is(SEP10_CHAL_NO_OPERATIONS)
    )
}

#[test]
fn first_not_data() {
    let mut op = lead();
    op.body = OperationBody::Inflation;
    let raw = challenge(tx(vec![op, web()]));
    assert!(
        verify_sep10_challenge(&raw, &input())
            .unwrap_err()
            .is(SEP10_CHAL_INVALID_OPERATION)
    )
}

#[test]
fn missing_explicit_account() {
    let mut op = lead();
    op.source_account = None;
    let raw = challenge(tx(vec![op, web()]));
    assert!(
        verify_sep10_challenge(&raw, &input())
            .unwrap_err()
            .is(SEP10_CHAL_INVALID_OPERATION)
    )
}

#[test]
fn unexpected_client() {
    let mut op = lead();
    op.source_account = Some(server().public_key().into());
    let raw = challenge(tx(vec![op, web()]));
    assert!(
        verify_sep10_challenge(&raw, &input())
            .unwrap_err()
            .is(SEP10_CHAL_ACCOUNT_MISMATCH)
    )
}

#[test]
fn wrong_home_domain() {
    let op = manage(
        "other.test auth",
        &[7; 64],
        Some(user().public_key().into()),
    );
    let raw = challenge(tx(vec![op, web()]));
    let e = verify_sep10_challenge(&raw, &input()).unwrap_err();
    assert!(e.is(SEP10_CHAL_INVALID_HOME_DOMAIN));
    assert_eq!(e.data().unwrap()["actual"], "other.test")
}

#[test]
fn missing_suffix() {
    let op = manage(HOME, &[7; 64], Some(user().public_key().into()));
    let raw = challenge(tx(vec![op, web()]));
    assert!(
        verify_sep10_challenge(&raw, &input())
            .unwrap_err()
            .is(SEP10_CHAL_INVALID_HOME_DOMAIN)
    )
}

#[test]
fn short_nonce() {
    let op = manage(
        "example.test auth",
        &[7; 63],
        Some(user().public_key().into()),
    );
    let raw = challenge(tx(vec![op, web()]));
    let e = verify_sep10_challenge(&raw, &input()).unwrap_err();
    assert!(e.is(SEP10_CHAL_INVALID_NONCE));
    assert_eq!(e.data().unwrap()["actualLength"], 63)
}

#[test]
fn absent_nonce() {
    let mut op = lead();
    let OperationBody::ManageData(d) = &mut op.body else {
        unreachable!()
    };
    d.data_value = None;
    let raw = challenge(tx(vec![op, web()]));
    let e = verify_sep10_challenge(&raw, &input()).unwrap_err();
    assert!(e.is(SEP10_CHAL_INVALID_NONCE));
    assert_eq!(e.data().unwrap()["actualLength"], 0)
}

#[test]
fn unrequested_memo() {
    let raw = challenge(Transaction {
        memo: Memo::Id(0),
        ..ordinary()
    });
    assert!(
        verify_sep10_challenge(&raw, &input())
            .unwrap_err()
            .is(SEP10_CHAL_MEMO_MISMATCH)
    )
}

#[test]
fn missing_memo() {
    let mut p = input();
    p.request.memo = Some(123);
    assert!(
        verify_sep10_challenge(&wire10(), &p)
            .unwrap_err()
            .is(SEP10_CHAL_MEMO_MISMATCH)
    )
}

#[test]
fn wrong_memo_id() {
    let raw = challenge(Transaction {
        memo: Memo::Id(3),
        ..ordinary()
    });
    let mut p = input();
    p.request.memo = Some(4);
    assert!(
        verify_sep10_challenge(&raw, &p)
            .unwrap_err()
            .is(SEP10_CHAL_MEMO_MISMATCH)
    )
}

#[test]
fn wrong_memo_type() {
    let raw = challenge(Transaction {
        memo: Memo::Text("4".try_into().unwrap()),
        ..ordinary()
    });
    let mut p = input();
    p.request.memo = Some(4);
    assert!(
        verify_sep10_challenge(&raw, &p)
            .unwrap_err()
            .is(SEP10_CHAL_MEMO_MISMATCH)
    )
}

#[test]
fn missing_web_auth_domain() {
    let raw = challenge(tx(vec![lead()]));
    assert!(
        verify_sep10_challenge(&raw, &input())
            .unwrap_err()
            .is(SEP10_CHAL_INVALID_WEB_AUTH_DOMAIN)
    )
}

#[test]
fn duplicate_web_auth_domain() {
    let raw = challenge(tx(vec![lead(), web(), web()]));
    assert!(
        verify_sep10_challenge(&raw, &input())
            .unwrap_err()
            .is(SEP10_CHAL_INVALID_WEB_AUTH_DOMAIN)
    )
}

#[test]
fn wrong_web_domain_source() {
    let mut op = web();
    op.source_account = Some(user().public_key().into());
    let raw = challenge(tx(vec![lead(), op]));
    assert!(
        verify_sep10_challenge(&raw, &input())
            .unwrap_err()
            .is(SEP10_CHAL_INVALID_WEB_AUTH_DOMAIN)
    )
}

#[test]
fn wrong_web_domain_value() {
    let raw = challenge(tx(vec![
        lead(),
        manage("web_auth_domain", b"not-auth.example.test", None),
    ]));
    assert!(
        verify_sep10_challenge(&raw, &input())
            .unwrap_err()
            .is(SEP10_CHAL_INVALID_WEB_AUTH_DOMAIN)
    )
}

#[test]
fn non_data_extension() {
    let mut op = web();
    op.body = OperationBody::Inflation;
    let raw = challenge(tx(vec![lead(), web(), op]));
    let e = verify_sep10_challenge(&raw, &input()).unwrap_err();
    assert!(e.is(SEP10_CHAL_INVALID_OPERATION));
    assert_eq!(e.data().unwrap()["index"], 2)
}

#[test]
fn bad_extension_source() {
    let raw = challenge(tx(vec![
        lead(),
        web(),
        manage("extra", b"ok", Some(user().public_key().into())),
    ]));
    assert!(
        verify_sep10_challenge(&raw, &input())
            .unwrap_err()
            .is(SEP10_CHAL_INVALID_OPERATION)
    )
}

#[test]
fn unexpected_domain() {
    assert!(
        verify_sep10_challenge(&domain10(), &input())
            .unwrap_err()
            .is(SEP10_CHAL_CLIENT_DOMAIN_UNEXPECTED)
    )
}

#[test]
fn duplicate_domain() {
    let raw = challenge(tx(vec![lead(), web(), domain_op(), domain_op()]));
    assert!(
        verify_sep10_challenge(&raw, &joined())
            .unwrap_err()
            .is(SEP10_CHAL_CLIENT_DOMAIN_UNEXPECTED)
    )
}

#[test]
fn incorrect_domain_value() {
    let mut p = joined();
    p.request.client_domain = Some("other.test".into());
    assert!(
        verify_sep10_challenge(&domain10(), &p)
            .unwrap_err()
            .is(SEP10_CHAL_CLIENT_DOMAIN_VALUE_MISMATCH)
    )
}

#[test]
fn absent_domain_key() {
    let mut p = joined();
    p.client_domain_account = None;
    assert!(
        verify_sep10_challenge(&domain10(), &p)
            .unwrap_err()
            .is(SEP10_CHAL_CLIENT_DOMAIN_SIGNING_KEY)
    )
}

#[test]
fn wrong_domain_signer() {
    let mut p = joined();
    p.client_domain_account = Some(user().public_key());
    assert!(
        verify_sep10_challenge(&domain10(), &p)
            .unwrap_err()
            .is(SEP10_CHAL_CLIENT_DOMAIN_SIGNING_KEY)
    )
}

#[test]
fn server_not_signed() {
    let raw = wire::base64(&envelope(ordinary())).unwrap();
    assert!(
        verify_sep10_challenge(&raw, &input())
            .unwrap_err()
            .is(SEP10_CHAL_INVALID_SERVER_SIGNATURE)
    )
}

#[test]
fn wrong_server_signature() {
    let raw = user()
        .sign_transaction_xdr(&envelope(ordinary()), TESTNET)
        .unwrap();
    assert!(
        verify_sep10_challenge(&raw, &input())
            .unwrap_err()
            .is(SEP10_CHAL_INVALID_SERVER_SIGNATURE)
    )
}

#[test]
fn fee_bump_is_not_a_challenge() {
    let fee_bump =
        stellar_colibri::wrap_fee_bump(pending10().transaction(), server().public_key(), 200)
            .unwrap();
    assert!(
        verify_sep10_challenge(&wire::base64(&fee_bump).unwrap(), &input())
            .unwrap_err()
            .is(SEP10_CHAL_INVALID_XDR)
    )
}

#[tokio::test]
async fn legacy_v0() {
    let PublicKey::PublicKeyTypeEd25519(source) = server().public_key().0;
    let tx = TransactionEnvelope::TxV0(TransactionV0Envelope {
        tx: TransactionV0 {
            source_account_ed25519: source,
            operations: ordinary().operations,
            time_bounds: Some(time_bounds()),
            ..Default::default()
        },
        ..Default::default()
    });
    let raw = server().sign_transaction_xdr(&tx, TESTNET).unwrap();
    let proof = verify_sep10_challenge(&raw, &input()).unwrap();
    let signed = sign_sep10_transaction(proof.transaction(), TESTNET, &user())
        .await
        .unwrap();
    assert_eq!(signer::signatures(&signed).len(), 2)
}
