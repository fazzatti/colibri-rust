use super::*;

#[test]
fn export_does_not_modify_private_cause() {
    let error = BLDV_025
        .failure()
        .with_meta(json!({"cause":{"private":"do not print"},"data":{"exitCode":1}}));
    let json = serialize_build_verification_error(&error);
    assert_eq!(json["meta"]["cause"], json!({"type":"Object"}));
    assert_eq!(json["meta"]["data"]["exitCode"], 1);
    assert_eq!(
        error.meta.as_ref().unwrap()["cause"]["private"],
        "do not print"
    );
}

#[test]
fn preserves_typed_cause_code_without_recursive_metadata() {
    let cause = BLDV_014.data(json!({"payload":"private"}));
    let error = BLDV_009.caused_by(cause);
    let snapshot = serialize_build_verification_error(&error);
    assert_eq!(snapshot["meta"]["cause"]["code"], "BLDV_014");
    assert!(!snapshot.to_string().contains("private"));
}

#[test]
fn hides_operating_system_error_details() {
    let error = BLDV_041.caused_by(std::io::Error::other("private executable name"));
    let snapshot = serialize_build_verification_error(&error);
    assert_eq!(snapshot["meta"]["cause"]["type"], "io::Error");
    assert!(!snapshot.to_string().contains("private"));
}

#[test]
fn native_error_cannot_expose_custom_fields() {
    let error = BLDV_045.caused_by("not a number".parse::<u32>().unwrap_err());
    let snapshot = serialize_build_verification_error(&error);
    assert_eq!(snapshot["meta"]["cause"], json!({"type":"Error"}));
}

#[test]
fn handles_raw_array_causes_without_binary_expansion() {
    let error =
        BLDV_025.data(json!({"nested":{"cause":[1,2,3]},"items":[1,true,null,"unchanged"]}));
    let snapshot = serialize_build_verification_error(&error);
    assert_eq!(
        snapshot["meta"]["data"]["nested"]["cause"],
        json!({"type":"Array"})
    );
    assert_eq!(
        snapshot["meta"]["data"]["items"],
        json!([1, true, null, "unchanged"])
    );
}

#[test]
fn metadata_depth_is_bounded() {
    let mut meta = json!({"secret":"unreachable"});
    for _ in 0..70 {
        meta = Value::Array(vec![meta]);
    }
    let error = BLDV_014.failure().with_meta(meta);
    let snapshot = serialize_build_verification_error(&error).to_string();
    assert!(snapshot.contains("[Maximum serialization depth exceeded]"));
    assert!(!snapshot.contains("unreachable"));
}

#[test]
fn preserves_nested_and_large_numeric_values() {
    let error = BLDV_014
        .data(json!({"amount":u128::MAX}))
        .with_details("overflow")
        .with_diagnostic(stellar_colibri::error::Diagnostic {
            root_cause: "large".into(),
            suggestion: "reduce".into(),
            materials: vec![],
        });
    let json = serialize_build_verification_error(&error);
    assert_eq!(json["details"], "overflow");
    assert_eq!(json["diagnostic"]["suggestion"], "reduce");
    assert_eq!(
        json["meta"]["data"]["amount"].to_string(),
        u128::MAX.to_string()
    );
}

#[test]
fn fallback_for_nonobject_metadata_is_still_serializable() {
    let error = BLDV_014
        .failure()
        .with_meta(json!(["raw"]))
        .with_cause(BLDV_009.failure());
    let report = BuildVerificationFailureReport::from_error(&error);
    assert_eq!(report.error["code"], "BLDV_014");
    assert_eq!(report.error["meta"]["cause"]["code"], "BLDV_009");
    assert_eq!(report.evidence, None);
    assert!(report.logs.is_empty());
}

#[test]
fn uses_identity_fields_when_no_snapshot_metadata_exists() {
    let error = BLDV_014.failure();
    let snapshot = serialize_build_verification_error(&error);
    assert_eq!(snapshot["name"], error.name);
    assert_eq!(snapshot["source"], error.source);
    assert_eq!(snapshot["domain"], error.domain);
    assert_eq!(snapshot["message"], error.message);
    assert_eq!(snapshot["code"], error.code);
}

#[test]
fn deep_scalar_keeps_its_exact_value() {
    let mut meta = json!(42);
    for _ in 0..31 {
        meta = Value::Array(vec![meta]);
    }
    let err = BLDV_008.failure().with_meta(meta.clone());
    assert_eq!(serialize_build_verification_error(&err)["meta"], meta);
}

#[test]
fn retains_existing_diagnostics_when_adding_cause_summary() {
    let err = BLDV_008
        .data(json!({"message":"keep"}))
        .with_cause(BLDV_011.failure());
    let value = serialize_build_verification_error(&err);
    assert_eq!(value["meta"]["data"]["message"], "keep");
    assert_eq!(value["meta"]["cause"]["code"], "BLDV_011");
}
