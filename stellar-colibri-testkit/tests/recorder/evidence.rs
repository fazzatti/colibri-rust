use super::*;

#[test]
fn matches_reference_redaction() {
    let data = oracle();
    assert_eq!(
        snapshot(&data["values"], Default::default()),
        data["snapshot"]
    );
}

#[test]
fn redacts_nested_secrets() {
    let fields = json!({"public":"visible","inner":{"password":"abc","apiKey":"y","privateKey":"x","seed":"y","signer":["a"],"authorization":"secret","SIGNATURE":"s","token":"bearer"}});
    let safe = snapshot(&fields, Default::default());
    assert_eq!(safe["public"], "visible");
    assert!(
        safe["inner"]
            .as_object()
            .unwrap()
            .values()
            .all(|v| v == "[redacted]")
    );
}

#[test]
fn byte_summary_is_opaque() {
    assert_eq!(byte_summary(&[1, 2, 3]), "[bytes: 3]");
}

#[test]
fn redacts_after_custom_sanitizer() -> Result<()> {
    let options = RecorderOptions {
        sanitize: Some(Arc::new(|data| {
            Ok(json!({"newSecret":"a","original":data}))
        })),
        ..Default::default()
    };
    let output = options.sanitize(&json!({"password":"pass"}))?;
    assert_eq!(output["newSecret"], "[redacted]");
    assert_eq!(output["original"]["password"], "[redacted]");
    Ok(())
}

#[test]
fn unicode_boundary_is_preserved() {
    let output = snapshot(
        &json!("🐦êz"),
        EvidenceLimits {
            string_length: 2,
            ..Default::default()
        },
    );
    assert_eq!(output, "🐦ê…[truncated]");
}

#[test]
fn limits_recursive_objects() {
    let output = snapshot(
        &json!({"value":{"nest":1}}),
        EvidenceLimits {
            depth: 1,
            ..Default::default()
        },
    );
    assert_eq!(output["value"], "[depth limit]");
}

#[test]
fn limits_nested_arrays() {
    let output = snapshot(
        &json!([["innermost"]]),
        EvidenceLimits {
            depth: 1,
            ..Default::default()
        },
    );
    assert_eq!(output[0], "[depth limit]");
}

#[test]
fn omitted_array_entries_are_counted() {
    let output = snapshot(
        &json!([1, 2, 3]),
        EvidenceLimits {
            entries: 1,
            ..Default::default()
        },
    );
    assert_eq!(output, json!([1, "[2 entries omitted]"]));
}

#[test]
fn omitted_object_entries_are_counted() {
    let output = snapshot(
        &json!({"a":true,"b":null,"c":1}),
        EvidenceLimits {
            entries: 1,
            ..Default::default()
        },
    );
    assert_eq!(output, json!({"a":true,"[truncated]":2}));
}

#[test]
fn preserves_exact_integer_and_ordinary_data() {
    let data = json!({"huge":i128::MAX,"null":null,"bool":true,"__proto__":"text"});
    assert_eq!(snapshot(&data, Default::default()), data);
}

#[test]
fn preserves_stable_error_code_and_source_message() {
    let error = GEN_000.caused_by(std::io::Error::other("fixture"));
    let snapshot = error_snapshot(&error, Default::default());
    assert_eq!(snapshot["code"], GEN_000.code);
    assert_eq!(snapshot["cause"]["message"], "fixture");
}

#[test]
fn handles_non_colibri_errors() {
    let snapshot = error_snapshot(&std::io::Error::other("fixture"), Default::default());
    assert_eq!(snapshot, json!({"name":"Error","message":"fixture"}));
}

#[test]
fn failing_sanitizer_returns_structured_error() {
    let options = RecorderOptions {
        sanitize: Some(Arc::new(|_| Err(plugin_failure()))),
        ..Default::default()
    };
    assert!(options.sanitize(&json!({})).unwrap_err().is(GEN_000));
}

#[test]
fn catches_sanitizer_panics() {
    let options = RecorderOptions {
        sanitize: Some(Arc::new(|_| panic!("test sanitizer"))),
        ..Default::default()
    };
    assert!(options.sanitize(&json!({})).unwrap_err().is(TTO_REC_002));
}
