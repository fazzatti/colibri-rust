use super::*;
use stellar_colibri::Account;

#[test]
fn account_backends_retain_the_native_address_type() {
    let signer = local();
    let account = NativeAccount::from(signer.clone());
    let backend: &dyn Account<Address = AccountId> = &account;
    assert_eq!(backend.address(), &signer.public_key());
}

#[test]
fn account_backends_produce_exact_account_ledger_keys() {
    let signer = local();
    let account = NativeAccount::from(signer.clone());
    let backend: &dyn Account<Address = AccountId> = &account;
    assert_eq!(
        backend.account_key(),
        LedgerKey::Account(LedgerKeyAccount {
            account_id: signer.public_key()
        })
    );
}

#[test]
fn account_backends_preserve_pool_share_trustlines() {
    let signer = local();
    let account = NativeAccount::from(signer.clone());
    let backend: &dyn Account<Address = AccountId> = &account;
    let asset = TrustLineAsset::PoolShare(PoolId(Hash([8; 32])));
    assert_eq!(
        backend.trustline_key(asset.clone()),
        LedgerKey::Trustline(LedgerKeyTrustLine {
            account_id: signer.public_key(),
            asset
        })
    );
}
