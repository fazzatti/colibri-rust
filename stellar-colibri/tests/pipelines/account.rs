use super::*;
use stellar_colibri::NativeAccount;

#[test]
fn native_account_supplies_both_signing_roles() {
    let src = signer();
    let account = NativeAccount::from(src.clone());
    let config = TransactionConfig::from_account(&account).unwrap();
    assert_eq!(config.source, MuxedAccount::from(src.public_key()));
    assert!(config.signers.envelopes[0].signs_for(&src.address()));
    assert!(config.signers.auth[0].signs_for(&src.address()));
    assert!(config.signers.preauthorized.is_empty());
}

#[test]
fn address_only_account_requires_explicit_signing_policy() {
    let account = NativeAccount::new(signer().public_key());
    let err = TransactionConfig::from_account(&account).err().unwrap();
    assert!(err.is(ACC_NAT_004));
}
