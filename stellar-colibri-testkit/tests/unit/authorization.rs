use super::*;

fn extra(e: &StellarEnv, keys: Vec<SignerKey>) -> TransactionEnvelope {
    let cond = Preconditions::V2(PreconditionsV2 {
        extra_signers: keys.try_into().unwrap(),
        ..Default::default()
    });
    let t = Transaction {
        cond,
        ..build(e, 1, vec![op(xlm(2, 100))])
    };
    sign(e, unsigned(t), &[1])
}
fn add(t: &TransactionEnvelope, hint: [u8; 4], signature: Vec<u8>) -> TransactionEnvelope {
    let mut v = tx::inner(t);
    let mut sigs = v.signatures.to_vec();
    sigs.push(DecoratedSignature {
        hint: SignatureHint(hint),
        signature: Signature(signature.try_into().unwrap()),
    });
    v.signatures = sigs.try_into().unwrap();
    TransactionEnvelope::Tx(v)
}
#[test]
fn additional_signatures_hashx_and_signed_payloads() {
    let e = env();
    let k = SignerKey::Ed25519(pk(3));
    let t = extra(&e, vec![k.clone()]);
    rejected(&e, t.clone(), Tr::TxBadAuth);
    rejected(&e, extra(&e, vec![k.clone(), k.clone()]), Tr::TxMalformed);
    rejected(&e, add(&t, [0; 4], vec![1]), Tr::TxBadAuth);
    assert!(e.execute(sign(&e, t, &[3])).unwrap().is_success());
    let t = extra(&e, vec![k, SignerKey::Ed25519(pk(4))]);
    assert!(e.execute(sign(&e, t, &[3, 4])).unwrap().is_success());
    let preimage = b"a short fixture";
    let h = digest(preimage);
    let hint = h[28..].try_into().unwrap();
    let t = extra(&e, vec![SignerKey::HashX(Uint256(h))]);
    rejected(&e, add(&t, hint, vec![0]), Tr::TxBadAuth);
    assert!(
        e.execute(add(&t, hint, preimage.to_vec()))
            .unwrap()
            .is_success()
    );
    let payload = b"abc";
    let t = extra(
        &e,
        vec![SignerKey::Ed25519SignedPayload(
            SignerKeyEd25519SignedPayload {
                ed25519: pk(2),
                payload: payload.to_vec().try_into().unwrap(),
            },
        )],
    );
    let mut hint: [u8; 4] = pk(2).0[28..].try_into().unwrap();
    for (a, b) in hint.iter_mut().zip(payload) {
        *a ^= b;
    }
    let sig = key(2).sign(payload).unwrap();
    assert!(e.execute(add(&t, hint, sig.to_vec())).unwrap().is_success());
    let invalid = (0..=255)
        .map(|x| [x; 32])
        .find(|b| ed25519_dalek::VerifyingKey::from_bytes(b).is_err())
        .unwrap();
    rejected(
        &e,
        extra(&e, vec![SignerKey::Ed25519(Uint256(invalid))]),
        Tr::TxBadAuth,
    );
}

#[test]
fn preauthorized_envelope_is_one_time_and_bound_to_the_network() {
    let e = env();
    let mut t = build(&e, 1, vec![op(xlm(2, 12))]);
    t.seq_num.0 += 1;
    let t = unsigned(t);
    let h = t.hash(digest(&e.config().passphrase)).unwrap();
    ok(
        &e,
        1,
        Op::SetOptions(SetOptionsOp {
            master_weight: Some(0),
            signer: Some(Signer {
                key: SignerKey::PreAuthTx(Uint256(h)),
                weight: 1,
            }),
            ..Default::default()
        }),
    );
    rejected(&e, signed(&e, 1, xlm(2, 11)), Tr::TxBadAuth);
    assert!(e.execute(t.clone()).unwrap().is_success());
    assert!(account(&e, 1).signers.is_empty());
    assert_eq!(account(&e, 1).num_sub_entries, 0);
    assert_eq!(e.submit(t).unwrap(), Admission::Duplicate(h));
    let bad = key(2)
        .sign_envelope(
            &unsigned(build(&e, 2, vec![op(xlm(3, 1))])),
            "Other test network",
        )
        .unwrap();
    rejected(&e, bad, Tr::TxBadAuth);
}

#[test]
fn fee_changes_and_fixture_replacements_never_debit_more_than_bid() {
    let e = env();
    e.set_mode(CloseMode::Manual);
    e.submit(signed(&e, 1, xlm(2, 1))).unwrap();
    e.set_base_fee(300);
    let r = e.close_ledger().unwrap().remove(0);
    assert_eq!(r.result.result, Tr::TxInsufficientFee);
    assert_eq!(r.result.fee_charged, 100);
    e.submit(signed(&e, 2, xlm(1, 1))).unwrap();
    let mut a = account(&e, 2);
    a.balance = 20;
    e.put_entry(fixture(LedgerEntryData::Account(a)), None)
        .unwrap();
    let r = e.close_ledger().unwrap().remove(0);
    assert_eq!(r.result.result, Tr::TxInsufficientBalance);
    assert_eq!(r.result.fee_charged, 20);
}
