use serde_json::json;
use std::error::Error;
use std::io::Error as Io;
use stellar_colibri::{
    ColibriError, ErrorCode,
    error::{Diagnostic, codes::*},
    transaction as tx,
    wire::diagnostics::{self as d, AuthField::*},
    xdr::*,
};
fn advice() -> Diagnostic {
    Diagnostic {
        root_cause: "Input".into(),
        suggestion: "Correct the input".into(),
        materials: vec![],
    }
}

#[test]
fn no_deadline_for_unbounded_envelope() {
    let e = TransactionEnvelope::Tx(Default::default());
    assert_eq!(tx::timeout_seconds(&e, 30), None)
}

#[test]
fn bounded_default() {
    let e = HLP_BND_01.error("Validation failed");
    assert_eq!(e.details.as_deref(), Some("An unexpected error occurred"));
    assert!(e.source().is_none())
}

#[test]
fn blank_default() {
    let e = HLP_STR_00.error("Validation failed");
    assert_eq!(e.details.as_deref(), Some("An unexpected error occurred"));
    assert!(e.source().is_none())
}

#[test]
fn invalid_contract_default() {
    let e = HLP_GTR_03.error("Validation failed");
    assert_eq!(e.details.as_deref(), Some("An unexpected error occurred"));
    assert!(e.source().is_none())
}

#[test]
fn missing_hash_default() {
    let e = HLP_GTR_04.error("Validation failed");
    assert_eq!(e.details.as_deref(), Some("An unexpected error occurred"));
    assert!(e.source().is_none())
}

#[test]
fn missing_contract_default() {
    let e = HLP_GTR_05.error("Validation failed");
    assert_eq!(e.details.as_deref(), Some("An unexpected error occurred"));
    assert!(e.source().is_none())
}

#[test]
fn explicit_data_preserved() {
    let e = HLP_GTR_03
        .error("Validation failed")
        .with_details("Why")
        .with_cause(Io::other("failure"))
        .with_diagnostic(advice())
        .with_data(json!({"address":"invalid"}));
    assert_eq!(e.details.as_deref(), Some("Why"));
    assert_eq!(e.diagnostic, Some(advice()));
    assert_eq!(e.source().unwrap().to_string(), "failure");
    assert_eq!(e.data().unwrap()["address"], "invalid")
}

#[test]
fn absent_detail_in_consumer_context() {
    let e = ColibriError::new(
        "helpers",
        "consumer/helper",
        "HLP_GTR_03",
        "Validation failed",
    )
    .with_diagnostic(advice());
    assert_eq!(e.details, None);
    assert_eq!(e.source, "consumer/helper");
    assert_eq!(e.diagnostic, Some(advice()))
}

#[test]
fn timeout_accessor_typed_error() {
    let e = HLP_TX_01.wrap(HLP_STR_00.error("already known").with_details("typed"));
    assert!(e.is(HLP_STR_00));
    assert_eq!(e.details.as_deref(), Some("typed"))
}

#[test]
fn timeout_accessor_foreign_cause() {
    let e = HLP_TX_01.wrap(Io::other("Broken envelope accessor"));
    assert!(e.is(HLP_TX_01));
    assert_eq!(e.message, "Broken envelope accessor");
    assert!(e.source().unwrap().is::<Io>())
}

#[test]
fn operations_accessor_typed_error() {
    let e = HLP_TX_02.wrap(HLP_STR_00.failure());
    assert!(e.is(HLP_STR_00))
}

#[test]
fn operations_accessor_foreign_cause() {
    let e = HLP_TX_02.wrap(Io::other("tx"));
    assert!(e.is(HLP_TX_02));
    assert!(e.source().unwrap().is::<Io>())
}

#[test]
fn hash_metadata_typed_error() {
    let e = HLP_GTR_01.wrap(HLP_STR_00.failure());
    assert!(e.is(HLP_STR_00))
}

#[test]
fn hash_metadata_adapter() {
    let e = HLP_GTR_01
        .wrap(Io::other("metadata"))
        .with_data(json!({"resultMetaXdr":"original"}));
    assert!(e.is(HLP_GTR_01));
    assert!(e.source().unwrap().is::<Io>());
    assert_eq!(e.data().unwrap()["resultMetaXdr"], "original")
}

#[test]
fn contract_metadata_typed_error() {
    let e = HLP_GTR_02.wrap(HLP_STR_00.failure());
    assert!(e.is(HLP_STR_00))
}

#[test]
fn contract_metadata_adapter() {
    let e = HLP_GTR_02
        .wrap(Io::other("metadata"))
        .with_data(json!({"resultMetaXdr":"original"}));
    assert!(e.is(HLP_GTR_02));
    assert!(e.source().unwrap().is::<Io>());
    assert_eq!(e.data().unwrap()["resultMetaXdr"], "original")
}

#[test]
fn unique_xdr_codes() {
    let xdr: Vec<_> = ALL
        .iter()
        .filter(|c| c.code.starts_with("HLP_XDR"))
        .collect();
    assert_eq!(xdr.len(), 19);
    assert!(xdr.windows(2).all(|w| w[0].code < w[1].code))
}

#[test]
fn unknown_asset() {
    let e = d::asset("invalid");
    assert!(e.is(HLP_XDR_05));
    assert_eq!(e.message, "Unknown asset type: invalid");
    assert_eq!(e.data().unwrap()["assetType"], "invalid")
}

#[test]
fn unknown_change_trust() {
    let e = d::change_trust_asset("invalid");
    assert!(e.is(HLP_XDR_06));
    assert_eq!(e.message, "Unknown ChangeTrustAsset type: invalid");
    assert_eq!(e.data().unwrap()["assetType"], "invalid")
}

#[test]
fn unknown_muxed() {
    let e = d::muxed_account("invalid");
    assert!(e.is(HLP_XDR_07));
    assert_eq!(e.message, "Unknown muxed account type: invalid");
    assert_eq!(e.data().unwrap()["assetType"], "invalid")
}

#[test]
fn invalid_xdr() {
    let e = d::invalid("corrupt");
    assert!(e.is(HLP_XDR_08));
    assert_eq!(e.message, "Failed to parse XDR: corrupt")
}

#[test]
fn invalid_xdr_cause() {
    let e = d::invalid("corrupt").with_cause(Io::other("original"));
    assert_eq!(e.source().unwrap().to_string(), "original")
}

#[test]
fn address_type_xdr() {
    let e = AddressType.error("AAAA");
    assert!(e.is(HLP_XDR_01));
    assert_eq!(e.data().unwrap()["value"]["authEntryXDR"], "AAAA")
}

#[test]
fn address_type_cause() {
    let e = AddressType.error("AAAA").with_cause(Io::other("original"));
    assert_eq!(e.source().unwrap().to_string(), "original")
}

#[test]
fn signer_xdr() {
    let e = d::AuthField::Signer.error("AAAA");
    assert!(e.is(HLP_XDR_02));
    assert_eq!(
        e.message,
        "Failed to get signer from SorobanAuthorizationEntry"
    );
    assert_eq!(e.data().unwrap()["value"]["authEntryXDR"], "AAAA")
}

#[test]
fn signer_cause() {
    let e = d::AuthField::Signer
        .error("AAAA")
        .with_cause(Io::other("original"));
    assert_eq!(e.source().unwrap().to_string(), "original")
}

#[test]
fn signer_credential_read() {
    let e = SignerCredentials
        .error("AAAA")
        .with_cause(Io::other("credentials"));
    assert!(e.is(HLP_XDR_13));
    assert!(e.source().is_some())
}

#[test]
fn signer_credential_missing() {
    let e = MissingSignerCredentials.error("BBBB");
    assert!(e.is(HLP_XDR_14));
    assert!(e.source().is_none())
}

#[test]
fn address_credential_read() {
    let e = AddressTypeCredentials
        .error("AAAA")
        .with_cause(Io::other("credentials"));
    assert!(e.is(HLP_XDR_15));
    assert!(e.source().is_some())
}

#[test]
fn address_credential_missing() {
    let e = MissingAddressTypeCredentials.error("BBBB");
    assert!(e.is(HLP_XDR_16));
    assert!(e.source().is_none())
}

#[test]
fn invalid_signer() {
    let e = d::invalid_signer("AAAA", "invalid");
    assert!(e.is(HLP_XDR_03));
    assert_eq!(
        e.message,
        "Invalid signer address extracted from SorobanAuthorizationEntry"
    )
}

#[test]
fn invalid_signer_data() {
    let e = d::invalid_signer("AAAA", "invalid");
    assert_eq!(
        e.data(),
        Some(&json!({"value":{"authEntryXDR":"AAAA","signer":"invalid"}}))
    )
}

#[test]
fn transaction_result() {
    let e = d::transaction_result("AAAA");
    assert!(e.is(HLP_XDR_04));
    assert_eq!(e.message, "Unexpected format of TransactionResult XDR")
}

#[test]
fn transaction_result_data() {
    let e = d::transaction_result("AAAA");
    assert_eq!(e.data(), Some(&json!({"value":{"errorResultXDR":"AAAA"}})))
}

#[test]
fn unsupported_value() {
    let e = d::unsupported_value("future");
    assert!(e.is(HLP_XDR_10));
    assert_eq!(e.data().unwrap()["value"]["scValType"], "future")
}

#[test]
fn unknown_value() {
    let e = d::unknown_value("unknown");
    assert!(e.is(HLP_XDR_11));
    assert_eq!(e.data().unwrap()["value"]["scValType"], "unknown")
}

#[test]
fn registry_covers_xdr() {
    assert_eq!(ErrorCode::lookup("HLP_XDR_12"), Some(HLP_XDR_12));
    assert!(
        ALL.iter()
            .filter(|c| c.code.starts_with("HLP_XDR"))
            .all(|c| ErrorCode::lookup(c.code) == Some(*c))
    )
}

#[test]
fn stable_xdr_provenance() {
    let e = d::invalid("reason");
    assert_eq!(e.domain, "helpers");
    assert_eq!(e.source, "@colibri/core/common/helpers/xdr");
    assert_eq!(e.data(), Some(&json!({})))
}

#[test]
fn untyped_signer_credentials() {
    let adapter = ColibriError::from_value(json!(42));
    let e = SignerCredentials.error("AAAA").with_cause(adapter);
    assert!(e.is(HLP_XDR_13));
    assert_eq!(
        e.source()
            .unwrap()
            .downcast_ref::<ColibriError>()
            .unwrap()
            .to_json()["meta"]["cause"],
        42
    )
}

#[test]
fn untyped_signer() {
    let e = d::AuthField::Signer
        .error("AAAA")
        .with_cause(ColibriError::from_value(json!("why")));
    assert_eq!(
        e.source()
            .unwrap()
            .downcast_ref::<ColibriError>()
            .unwrap()
            .to_json()["meta"]["cause"],
        "why"
    )
}

#[test]
fn untyped_address_credentials() {
    let e = AddressTypeCredentials
        .error("AAAA")
        .with_cause(ColibriError::from_value(json!(null)));
    assert!(e.is(HLP_XDR_15));
    assert!(e.source().unwrap().is::<ColibriError>())
}

#[test]
fn untyped_address() {
    let e = AddressType
        .error("AAAA")
        .with_cause(ColibriError::from_value(json!(["err"])));
    assert_eq!(
        e.source()
            .unwrap()
            .downcast_ref::<ColibriError>()
            .unwrap()
            .to_json()["meta"]["cause"],
        json!(["err"])
    )
}

#[test]
fn same_type_at_root_and_module() {
    use std::any::TypeId;
    assert_eq!(
        TypeId::of::<stellar_colibri::ColibriError>(),
        TypeId::of::<stellar_colibri::error::ColibriError>()
    );
    assert_eq!(
        TypeId::of::<stellar_colibri::StrKey>(),
        TypeId::of::<stellar_colibri::strkey::StrKey>()
    )
}

#[test]
fn typed_registry_key() {
    let id: ErrorCode = HLP_UNT_01;
    assert_eq!(ErrorCode::lookup(id.code).unwrap(), id);
    assert_eq!(id.condition, "INVALID_DECIMALS")
}
