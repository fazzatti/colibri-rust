use super::*;
use auth::inspect;

#[tokio::test]
async fn recursive_credential_signatures_match_expected_encodings() {
    let signed = tree()
        .sign_auth_entry(&entry(), 123, TESTNET, None)
        .await
        .unwrap();
    assert_eq!(wire::base64(&signed).unwrap(), oracle("tree"));
    let digest = auth::authorization_hash(&signed, 123, TESTNET).unwrap();
    let info = inspect(&signed);
    let leaf = &info.signers[2].signatures.as_ref().unwrap()[0];
    assert!(verify_signature(&leaf.public_key, &digest, &leaf.signature));
}

#[tokio::test]
async fn pure_delegation() {
    let delegated = DelegatedSigner::new(contract())
        .with_delegates(vec![
            DelegatedSigner::new(local().address()).with_signer(local()),
        ])
        .unwrap();
    let mut entry = entry();
    let SorobanCredentials::Address(c) = &mut entry.credentials else {
        panic!()
    };
    c.address = contract();
    let signed = delegated
        .sign_auth_entry(&entry, 19, TESTNET, None)
        .await
        .unwrap();
    let info = inspect(&signed);
    assert_eq!(info.signers[0].raw_signature, &ScVal::Void);
    assert!(info.signers[1].signed);
    assert!(!info.signed);
}

#[test]
fn canonical_sibling_order() {
    let root = DelegatedSigner::new(local().address())
        .with_delegates(vec![
            DelegatedSigner::new(contract()),
            DelegatedSigner::new(local().address()),
        ])
        .unwrap();
    let mut copy = root.nested_delegates().to_vec();
    copy.clear();
    assert_eq!(root.nested_delegates().len(), 2);
    assert_eq!(root.nested_delegates()[0].address(), &local().address());
    assert_eq!(root.nested_delegates()[1].address(), &contract());
}

#[test]
fn duplicate_siblings_rejected() {
    let failure = DelegatedSigner::new(local().address())
        .with_delegates(vec![tree(), tree()])
        .err()
        .unwrap();
    assert!(failure.is(SIG_DEL_001));
}

#[test]
fn targets_only_root() {
    let delegation = tree();
    assert!(delegation.signs_for(&local().address()));
    assert!(!delegation.signs_for(delegation.nested_delegates()[0].address()));
}

#[tokio::test]
async fn existing_tree_is_preserved() {
    let existing = wire::from_base64(oracle("tree")).unwrap();
    let passthrough = DelegatedSigner::new(local().address());
    assert_eq!(
        passthrough
            .sign_auth_entry(&existing, 1, TESTNET, None)
            .await
            .unwrap(),
        existing
    );
}

#[tokio::test]
async fn source_credentials_cannot_be_delegated() {
    let error = tree()
        .sign_auth_entry(&Default::default(), 19, TESTNET, None)
        .await
        .unwrap_err();
    assert!(error.is(SIG_DEL_002));
}

#[tokio::test]
async fn delegate_error_preserves_credential_address() {
    let key = local();
    key.destroy();
    let root = DelegatedSigner::new(key.address()).with_signer(key);
    let error = root
        .sign_auth_entry(&entry(), 19, TESTNET, None)
        .await
        .unwrap_err();
    assert!(error.is(SIG_DEL_003));
    assert_eq!(
        error.meta.as_ref().unwrap()["data"]["address"],
        oracle("publicKey")
    );
}

#[tokio::test]
async fn nested_delegated_failure_is_preserved() {
    let key = local();
    key.destroy();
    let failing = DelegatedSigner::new(contract()).with_signer(key);
    let outer = DelegatedSigner::new(local().address()).with_signer(failing);
    let error = outer
        .sign_auth_entry(&entry(), 19, TESTNET, None)
        .await
        .unwrap_err();
    assert!(error.is(SIG_DEL_003));
    let cause = std::error::Error::source(&error)
        .unwrap()
        .downcast_ref::<stellar_colibri::ColibriError>()
        .unwrap();
    assert!(cause.is(SIG_LOC_003));
}

#[test]
fn root_only_keeps_other_signatures() {
    let before = wire::from_base64(oracle("tree")).unwrap();
    let after = auth::with_signature(&before, 123, None, ScVal::Bool(false)).unwrap();
    assert_eq!(
        auth::signatures(&after)[1..],
        auth::signatures(&before)[1..]
    );
}

#[test]
fn sets_repeated_descendant_addresses_in_all_branches() {
    let other = DelegatedSigner::new(ScAddress::Account(account_id([7; 32])))
        .with_delegates(vec![DelegatedSigner::new(contract())])
        .unwrap();
    let root = DelegatedSigner::new(local().address())
        .with_delegates(vec![other, DelegatedSigner::new(contract())])
        .unwrap();
    let prepared = root.prepare(&v2(), 19).unwrap();
    let updated = auth::with_signature(&prepared, 19, Some(&contract()), ScVal::I32(42)).unwrap();
    assert_eq!(
        auth::signatures(&updated),
        [&ScVal::Void, &ScVal::Void, &ScVal::I32(42), &ScVal::I32(42)]
    );
}
