use serde_json::json;
use std::error::Error;
use stellar_colibri::{
    ColibriError, ErrorCode,
    error::{Diagnostic, ErrorInfo, codes::*},
};

#[test]
fn resolves_registered_failure_and_allows_plugin_family() {
    assert_eq!(ALL.len(), 678);
    assert!(ALL.windows(2).all(|pair| pair[0].code < pair[1].code));
    assert_eq!(ErrorCode::lookup("NET_002"), Some(NET_002));
    assert_eq!(ErrorCode::lookup("PLUTO"), None);
    const CUSTOM: ErrorCode = ErrorCode::new("CUSTOM", "NO_QUOTE", "app", "app/prices");
    let extension = CUSTOM.failure();
    assert!(extension.is(CUSTOM));
    assert_eq!(extension.domain, "app");
    assert_eq!(extension.message, "no quote");
    assert!(!extension.is(GEN_000));
}

#[test]
fn retains_structured_cause_and_user_advice() {
    let advice = Diagnostic {
        root_cause: "failed simulation".into(),
        suggestion: "restore archived entries".into(),
        materials: vec!["resource guide".into()],
    };
    let error = ColibriError::from_value(json!(["no-entry"])).with_diagnostic(advice.clone());
    assert_eq!(error.diagnostic, Some(advice));
    assert_eq!(
        error.to_json()["diagnostic"]["suggestion"],
        "restore archived entries"
    );
    assert_eq!(error.to_json()["meta"]["cause"][0], "no-entry");
    assert!(error.source().is_none());
}

#[test]
fn typed_fields_keep_exact_source() {
    let failure = NET_001.data(json!({"property":"type"}));
    assert_eq!(failure.code, "NET_001");
    assert_eq!(failure.source, "@colibri/core/network");
    assert_eq!(failure.data().unwrap()["property"], "type");
    assert_eq!(failure.to_string(), "NET_001: property not set");
}

#[test]
fn error_snapshot_has_no_unset_fields() {
    let failure = ColibriError::new("app", "consumer", "A_01", "failed");
    let snapshot = json!({"name":"ColibriError A_01","code":"A_01","domain":"app","message":"failed","source":"consumer"});
    assert_eq!(failure.to_json(), snapshot);
    let restored =
        ColibriError::from(serde_json::from_value::<ErrorInfo>(snapshot.clone()).unwrap());
    assert_eq!(json!(restored), snapshot);
    assert!(restored.data().is_none());
}

#[test]
fn supports_rust_downcast() {
    let err = GEN_000.failure();
    let object: &dyn Error = &err;
    assert!(object.is::<ColibriError>());
    assert!(!object.is::<std::io::Error>());
}

#[test]
fn unexpected_preserves_cause_without_serializing_secret_details() {
    let error = ColibriError::unexpected().with_cause(std::io::Error::other("sensitive"));
    assert_eq!(error.domain, "core");
    assert_eq!(error.source, "colibri");
    assert_eq!(error.source().unwrap().to_string(), "sensitive");
    assert!(!error.to_json().to_string().contains("sensitive"));
    assert!(!format!("{error:?}").contains("sensitive"));
}

#[test]
fn unexpected_defaults() {
    let error = ColibriError::unexpected();
    assert_eq!(error.code, "GEN_000");
    assert_eq!(error.message, "Unexpected error");
    assert_eq!(
        error.details.as_deref(),
        Some("An unexpected error occurred")
    );
}

#[test]
fn existing_typed_error_preserves_identity() {
    let error = NET_002.failure();
    let again = ColibriError::from_error(error.clone());
    assert!(std::ptr::eq(&*error, &*again));
    assert_ne!(again.with_details("new").details, error.details);
}

#[test]
fn non_error_values_use_general_failure() {
    assert!(ColibriError::from_value(json!(1)).is(GEN_000));
}

#[test]
fn preserves_native_error_and_message() {
    let error = ColibriError::from_error(std::io::Error::other("read failed"));
    assert_eq!(error.message, "read failed");
    assert!(error.source().unwrap().is::<std::io::Error>());
}

#[test]
fn custom_context_accepts_json_cause() {
    let error = ErrorCode::new("EXT", "APPLICATION", "plugin", "external")
        .error("rejected")
        .with_meta(json!({"cause":"no"}));
    assert_eq!(error.to_json()["code"], "EXT");
    assert_eq!(error.to_json()["meta"]["cause"], "no");
}

#[test]
fn wraps_xdr_error() {
    let error = ColibriError::from(stellar_colibri::xdr::Error::Invalid);
    assert!(error.is(HLP_XDR_09));
    assert!(error.source().unwrap().is::<stellar_colibri::xdr::Error>());
}
#[test]
fn preserves_reference_base_fee_advice_and_its_materials() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!("diagnostics.json")).unwrap();
    let err = BTX_002.failure().to_json();
    assert_eq!(err["message"], oracle["BTX_002"]["message"]);
    assert_eq!(err["diagnostic"], oracle["BTX_002"]["diagnostic"]);
    assert_eq!(err["details"], "The base fee must be greater than zero.");
}

#[test]
fn custom_error_code_with_same_number_does_not_inherit_foreign_guidance() {
    let code = ErrorCode::new("BTX_002", "MISSING_SETTING", "plugin", "company");
    let error = code.failure();
    assert_eq!(error.message, "missing setting");
    assert!(error.diagnostic.is_none());
    assert!(error.details.is_none());
}

#[test]
fn explicit_message_keeps_registered_advice() {
    let error = CONTR_005.error("load this contract first");
    assert_eq!(error.message, "load this contract first");
    assert!(
        error
            .diagnostic
            .as_ref()
            .unwrap()
            .suggestion
            .contains("property")
    );
}

#[test]
fn signing_advice_uses_the_native_constructor() {
    assert!(
        SIG_LOC_007
            .failure()
            .details
            .as_ref()
            .unwrap()
            .contains("LocalSigner::from_keypair")
    );
}
#[test]
fn septwenty_nine_guidance_identifies_the_recipient_as_the_source_of_memo_instructions() {
    let error = PLG_SEP29_004.data(json!({"operationIndex":0}));
    assert_eq!(
        error.message,
        "The destination requires a transaction memo."
    );
    assert_eq!(
        error.details.as_deref(),
        Some(
            "Supply the memo requested by the recipient. SEP-29 does not validate its type or contents."
        )
    );
}
