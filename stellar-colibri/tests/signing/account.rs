use super::*;

#[test]
fn address_accepts_ed25519() {
    let id = local().public_key();
    assert_eq!(
        NativeAccount::from_address(&id.to_string())
            .unwrap()
            .address(),
        &id
    );
}

#[test]
fn rejects_invalid_address_checksum() {
    let bad = oracle("publicKey").replace("OJR", "OJA");
    assert!(
        NativeAccount::from_address(&bad)
            .err()
            .unwrap()
            .is(ACC_NAT_001)
    );
}

#[test]
fn rejects_muxed_account_as_base() {
    let muxed = muxed_account(&local().public_key(), 1);
    assert!(
        NativeAccount::from_address(&muxed.to_string())
            .err()
            .unwrap()
            .is(ACC_NAT_005)
    );
}

#[test]
fn public_key_constructor() {
    assert_eq!(
        NativeAccount::from_public_key(&oracle("publicKey"))
            .unwrap()
            .address(),
        &local().public_key()
    );
}

#[test]
fn rejects_invalid_public_key() {
    assert!(
        NativeAccount::from_public_key("not an account")
            .err()
            .unwrap()
            .is(ACC_NAT_001)
    );
}

#[test]
fn uses_master_signer_address() {
    let account = NativeAccount::from_master_signer(local()).unwrap();
    assert_eq!(
        account.signer().unwrap().signing_account().unwrap(),
        *account.address()
    );
}

#[test]
fn generates_valid_muxed_address() {
    let muxed = NativeAccount::from(local()).muxed_address(99);
    assert!(StrKeyType::MuxedAddress.validate(&muxed.to_string()));
    assert_eq!(muxed.account_id(), local().public_key());
}

#[test]
fn different_ids_generate_different_addresses() {
    let a = NativeAccount::from(local());
    assert_ne!(a.muxed_address(1), a.muxed_address(2));
}

#[test]
fn rejects_noncanonical_id() {
    assert!(
        NativeAccount::from(local())
            .parse_muxed_address("0012")
            .unwrap_err()
            .is(ACC_NAT_002)
    );
}

#[test]
fn rejects_negative_id() {
    assert!(
        NativeAccount::from(local())
            .parse_muxed_address("-1")
            .unwrap_err()
            .is(ACC_NAT_002)
    );
}

#[test]
fn accepts_id_zero() {
    let a = NativeAccount::from(local());
    assert_eq!(a.parse_muxed_address("0").unwrap(), a.muxed_address(0));
}

#[test]
fn rejects_id_overflow() {
    assert!(
        NativeAccount::from(local())
            .parse_muxed_address("18446744073709551616")
            .unwrap_err()
            .is(ACC_NAT_002)
    );
}

#[test]
fn builds_account_key() {
    assert_eq!(
        NativeAccount::from(local()).account_key(),
        LedgerKey::Account(LedgerKeyAccount {
            account_id: local().public_key()
        })
    );
}

#[test]
fn builds_trustline_key() {
    let asset = TrustLineAsset::CreditAlphanum4(AlphaNum4 {
        asset_code: AssetCode4(*b"USDC"),
        issuer: account_id([1; 32]),
    });
    let key = NativeAccount::from(local()).trustline_key(asset.clone());
    assert_eq!(
        key,
        LedgerKey::Trustline(LedgerKeyTrustLine {
            account_id: local().public_key(),
            asset
        })
    );
}

#[test]
fn distinguishes_trustlines() {
    let a = NativeAccount::from(local());
    assert_ne!(
        a.trustline_key(TrustLineAsset::PoolShare(PoolId(Hash([7; 32])))),
        a.trustline_key(TrustLineAsset::PoolShare(PoolId(Hash([9; 32]))))
    );
}

#[test]
fn attaches_external_signer() {
    let a = NativeAccount::new(account_id([10; 32])).with_master_signer(local());
    assert_eq!(a.signer().unwrap().signer_key(), local().signer_key());
}

#[test]
fn unsigned_account_has_no_signer() {
    assert!(
        NativeAccount::new(account_id([0; 32]))
            .signer()
            .err()
            .unwrap()
            .is(ACC_NAT_004)
    );
}

#[test]
fn unsigned_account_can_be_muxed() {
    let a = NativeAccount::new(account_id([21; 32]));
    assert_eq!(a.muxed_address(4).account_id(), *a.address());
}
#[test]
fn muxed_contract_destination_has_the_same_identity_as_the_classic_address() {
    let account = NativeAccount::from(local());
    let classic = account.muxed_address(u64::MAX);
    let soroban = account.muxed_sc_address(u64::MAX);
    assert_eq!(classic.to_string(), soroban.to_string());
    assert_ne!(account.muxed_sc_address(1), soroban);
}
