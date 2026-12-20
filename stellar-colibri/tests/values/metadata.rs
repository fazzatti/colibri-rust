use serde_json::json;
use stellar_colibri::{error::codes::*, spec::*, wire, xdr::*};

fn module(sections: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut bytes = b"\0asm\x01\0\0\0".to_vec();
    for (name, payload) in sections {
        let len = 1 + name.len() + payload.len();
        assert!(len < 128);
        bytes.extend([0, len as u8, name.len() as u8]);
        bytes.extend(name.as_bytes());
        bytes.extend(payload);
    }
    bytes
}
fn metadata(key: &str, value: &str) -> Vec<u8> {
    wire::encode(&ScMetaEntry::ScMetaV0(ScMetaV0 {
        key: key.try_into().unwrap(),
        val: value.try_into().unwrap(),
    }))
    .unwrap()
}
fn method(name: &str) -> ScSpecEntry {
    ScSpecEntry::FunctionV0(ScSpecFunctionV0 {
        name: name.try_into().unwrap(),
        ..Default::default()
    })
}

#[test]
fn preserves_duplicate_metadata_sections_and_order() {
    let bytes = module(&[
        (
            "contractmetav0",
            [metadata("name", "a"), metadata("name", "a")].concat(),
        ),
        ("other", vec![42]),
        ("contractmetav0", metadata("name", "b")),
    ]);
    let data = ContractMetadata::from_wasm(&bytes).unwrap();
    assert_eq!(data.sections.len(), 2);
    assert_eq!(data.entries.len(), 3);
    assert_eq!(data.entries[1].entry_index, 1);
    assert_eq!(data.entries[2].section_index, 1);
    assert_eq!(data.entries[2].value, "b");
}

#[test]
fn absent_metadata() {
    assert_eq!(
        ContractMetadata::from_wasm(&module(&[])).unwrap(),
        ContractMetadata::default()
    );
}

#[test]
fn invalid_wasm_for_metadata() {
    assert!(
        ContractMetadata::from_wasm(b"bad")
            .unwrap_err()
            .is(CONTR_016)
    );
}

#[test]
fn metadata_section_failure_has_index() {
    let raw = module(&[
        ("contractmetav0", metadata("name", "valid")),
        ("contractmetav0", vec![1]),
    ]);
    let err = ContractMetadata::from_wasm(&raw).unwrap_err();
    assert!(err.is(CONTR_017));
    assert_eq!(err.data().unwrap(), &json!({"sectionIndex":1}));
}

#[test]
fn sep_declarations_keep_occurrences_and_malformed_diagnostics() {
    let raw = module(&[
        (
            "contractmetav0",
            [metadata("sep", "41,57,41"), metadata("SEP", "1")].concat(),
        ),
        (
            "contractmetav0",
            metadata("sep", ",01, 44,abc,9007199254740992"),
        ),
    ]);
    let report = ContractMetadata::from_wasm(&raw).unwrap().sep_claims();
    assert_eq!(report.seps, vec![41, 57]);
    assert_eq!(report.claims.len(), 3);
    assert_eq!(report.claims[2].value_index, 2);
    assert_eq!(report.invalid_claims.len(), 5);
    assert_eq!(
        report.invalid_claims[0].reason,
        InvalidSepClaimReason::Empty
    );
    assert_eq!(
        report.invalid_claims[1].reason,
        InvalidSepClaimReason::InvalidIdentifier
    );
    assert_eq!(report.invalid_claims[2].value, " 44");
    assert_eq!(
        report.invalid_claims[4].reason,
        InvalidSepClaimReason::UnsafeIdentifier
    );
    assert_eq!(report.invalid_claims[4].metadata.section_index, 1);
}

#[test]
fn claims_are_independent_of_interface_support() {
    let report = ContractMetadata::from_wasm(&module(&[("contractmetav0", metadata("sep", "41"))]))
        .unwrap()
        .sep_claims();
    assert!(report.claims(41).unwrap());
    assert!(!report.claims(44).unwrap());
}

#[test]
fn rejects_unsafe_sep_ids() {
    let claims = SepClaimAnalysis::default();
    assert!(claims.claims(0).unwrap_err().is(CONTR_018));
    assert_eq!(
        claims.claims(9007199254740992).unwrap_err().data().unwrap(),
        &json!({"sep":9007199254740992u64})
    );
}

#[test]
fn spec_sections_remain_ordered() {
    let raw = module(&[
        ("contractspecv0", wire::encode(&method("first")).unwrap()),
        ("contractspecv0", wire::encode(&method("second")).unwrap()),
    ]);
    let spec = Spec::from_wasm(&raw).unwrap();
    assert_eq!(spec.entries(), &[method("first"), method("second")]);
    assert_eq!(spec.functions().count(), 2);
}

#[test]
fn distinguishes_malformed_wasm_from_absent_spec() {
    assert!(Spec::from_wasm(b"bad").unwrap_err().is(CONTR_019));
    assert!(Spec::from_wasm(&module(&[])).unwrap_err().is(CONTR_007));
}

#[test]
fn malformed_abi_section_reports_index() {
    let raw = module(&[
        ("contractspecv0", wire::encode(&method("valid")).unwrap()),
        ("contractspecv0", vec![1, 2, 3]),
    ]);
    let failure = Spec::from_wasm(&raw).unwrap_err();
    assert!(failure.is(CONTR_020));
    assert_eq!(failure.data().unwrap(), &json!({"sectionIndex":1}));
}

#[test]
fn spec_static_helpers_preserve_entry_order_and_exact_xdr() {
    let wasm =
        include_bytes!("../../../verification/fixtures/contracts/bindings_demo_contract.wasm");
    let spec = Spec::from_wasm(wasm).unwrap();
    assert!(spec.functions().count() > 0);
    let bytes = spec.to_xdr().unwrap();
    assert_eq!(Spec::from_xdr(&bytes).unwrap(), spec);
    let encoded = spec.to_base64().unwrap();
    assert_eq!(Spec::from_base64(&encoded).unwrap(), spec);
    assert!(Spec::from_base64(&["invalid"]).is_err());
    assert!(Spec::from_xdr(&bytes[..bytes.len() - 1]).is_err());
}

#[test]
fn real_error_contract() {
    let spec = Spec::from_wasm(include_bytes!(
        "../../../verification/fixtures/contracts/errors_contract.wasm"
    ))
    .unwrap();
    let errors = spec.errors();
    assert!(!errors.is_empty());
    assert!(errors.values().flatten().all(|e| !e.name.is_empty()));
}

#[test]
fn real_protocol_28_compatibility_contract() {
    let spec = Spec::from_wasm(include_bytes!(
        "../../../verification/fixtures/contracts/protocol_28_compatibility_contract.wasm"
    ))
    .unwrap();
    assert!(spec.events().next().is_some());
    assert!(spec.functions().next().is_some());
}

#[test]
fn duplicate_method_is_ambiguous() {
    let spec = Spec::new(vec![method("duplicate"), method("duplicate")]);
    assert!(spec.function("duplicate").unwrap_err().is(SV_003));
}

#[test]
fn zero_result_methods_require_void() {
    let spec = Spec::new(vec![method("ping")]);
    assert_eq!(
        spec.decode_result("ping", &ScVal::Void).unwrap(),
        json!(null)
    );
    assert!(spec.decode_result("ping", &ScVal::Bool(true)).is_err());
}
