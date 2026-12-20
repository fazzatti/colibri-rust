use super::*;
use std::error::Error;
use stellar_colibri::ColibriError;

#[test]
fn signer_extraction_keeps_decoder_cause() {
    let error = auth::address_signer_from_xdr("AAAA").unwrap_err();
    assert!(error.is(HLP_XDR_02));
    let cause = error
        .source()
        .unwrap()
        .downcast_ref::<ColibriError>()
        .unwrap();
    assert!(cause.is(HLP_XDR_09));
    assert!(cause.source().unwrap().is::<stellar_colibri::xdr::Error>());
    assert_eq!(error.data().unwrap()["value"]["authEntryXDR"], "AAAA");
}

#[test]
fn address_type_extraction_keeps_decoder_cause() {
    let error = auth::address_type_from_xdr("AAAA").unwrap_err();
    assert!(error.is(HLP_XDR_01));
    let cause = error
        .source()
        .unwrap()
        .downcast_ref::<ColibriError>()
        .unwrap();
    assert!(cause.is(HLP_XDR_09));
    assert!(cause.source().unwrap().is::<stellar_colibri::xdr::Error>());
    assert_eq!(error.data().unwrap()["value"]["authEntryXDR"], "AAAA");
}

#[test]
fn identifies_a_v2_account() {
    let text = wire::base64(&v2()).unwrap();
    assert_eq!(
        auth::address_type_from_xdr(&text).unwrap(),
        ScAddressType::Account
    );
}

#[test]
fn reads_wallet_address() {
    let text = wire::base64(&entry()).unwrap();
    assert_eq!(
        auth::address_signer_from_xdr(&text).unwrap(),
        local().address()
    );
}

#[test]
fn source_account_is_well_formed_but_has_no_signer() {
    let auth = SorobanAuthorizationEntry {
        credentials: SorobanCredentials::SourceAccount,
        ..entry()
    };
    let text = wire::base64(&auth).unwrap();
    assert!(
        auth::address_signer_from_xdr(&text)
            .unwrap_err()
            .is(HLP_XDR_14)
    );
}
