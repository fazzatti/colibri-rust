use super::{schemas::*, *};
use ScSpecTypeDef as T;
use stellar_colibri::{
    interface::{standards::*, *},
    spec::{option, result, tuple, user_type},
};
const OFFICIAL: &[u8] =
    include_bytes!("../../../verification/fixtures/contracts/sep41_token_contract.wasm");
const CLAIMS: &[u8] =
    include_bytes!("../../../verification/fixtures/contracts/sep57_identity_claims_contract.wasm");
fn standard(f: Vec<Function>, t: Vec<UserType>) -> StandardProvider {
    StandardProvider::new(
        998,
        "1.2.3",
        Interface::new("example", "Example", f).with_types(t),
    )
}
fn oracle() -> Value {
    serde_json::from_str(include_str!("standards.json")).unwrap()
}
fn without_burn() -> Vec<ScSpecEntry> {
    Spec::from_wasm(OFFICIAL)
        .unwrap()
        .entries()
        .iter()
        .filter(|e| !matches!(e,ScSpecEntry::FunctionV0(f) if f.name.0.as_slice()==b"burn"))
        .cloned()
        .collect()
}

#[test]
fn token_versions_share_shapes_and_claims() {
    let contract = client().wasm(OFFICIAL);
    let current = SEP41.latest();
    let previous = SEP41.version("0.5.1").unwrap();
    assert_eq!(current.interface, previous.interface);
    assert!(contract.matches_interface(current).unwrap());
    assert!(contract.analyze_interface(previous).unwrap().matches);
    let inspected = contract.inspect_standards(&[previous, current]).unwrap();
    assert_eq!(
        inspected,
        inspect_standards(OFFICIAL, &[previous, current]).unwrap()
    );
    assert!(inspected[0].interface.matches);
    assert_eq!(inspected[0].claim, inspected[1].claim)
}

#[test]
fn token_missing_burn_whether_spec_or_contract() {
    let spec = Spec::new(without_burn());
    let c = client().contract(id()).with_spec(spec.clone());
    assert!(!spec.matches_interface(SEP41.latest()));
    assert_eq!(
        c.analyze_interface(SEP41.version("0.5.1").unwrap())
            .unwrap()
            .missing_functions,
        ["burn"]
    )
}

#[test]
fn token_wrong_burn_type() {
    let mut entries = without_burn();
    entries.push(procedure(
        "burn",
        vec![("from", T::Address), ("amount", T::U64)],
    ));
    let c = client().contract(id()).with_spec(Spec::new(entries));
    assert!(!c.matches_interface(SEP41.latest()).unwrap());
    assert_eq!(
        c.analyze_interface(SEP41.latest())
            .unwrap()
            .incompatible_functions[0]
            .differences[0]
            .path,
        "inputs[1].type"
    )
}

#[test]
fn extra_methods_do_not_change_interface() {
    let mut entries = Spec::from_wasm(OFFICIAL).unwrap().entries().to_vec();
    entries.push(procedure("extension", vec![]));
    assert!(Spec::new(entries).matches_interface(SEP41.latest()))
}
fn identity() -> Spec {
    Spec::new([
        procedure("verify_identity", vec![("user_address", T::Address)]),
        method(
            "recovery_target",
            vec![("old_account", T::Address)],
            option(T::Address),
        ),
    ])
}

#[test]
fn minimum_identity_requires_explicit_selection() {
    let spec = identity();
    assert!(spec.matches_interface(SEP57.minimum.identity_verifier.latest()));
    assert!(!spec.matches_interface(SEP57.reference.identity_verifier.latest()))
}

#[test]
fn earlier_identity_version() {
    let spec = identity();
    assert!(spec.matches_interface(SEP57.minimum.identity_verifier.version("0.3.0").unwrap()));
    assert!(!spec.matches_interface(SEP57.reference.identity_verifier.version("0.3.0").unwrap()))
}

#[test]
fn minimum_requires_recovery() {
    let spec = Spec::new(&identity().entries()[..1]);
    assert!(!spec.matches_interface(SEP57.minimum.identity_verifier.latest()))
}

#[test]
fn minimum_recovery_requires_option() {
    let spec = Spec::new([
        identity().entries()[0].clone(),
        method(
            "recovery_target",
            vec![("old_account", T::Address)],
            T::Address,
        ),
    ]);
    assert!(!spec.matches_interface(SEP57.minimum.identity_verifier.latest()))
}
fn hooks() -> Vec<ScSpecEntry> {
    let snapshot = user_type("AccountSnapshot").unwrap();
    let void = |name: &str| {
        ScSpecUdtUnionCaseV0::VoidV0(ScSpecUdtUnionCaseVoidV0 {
            name: name.try_into().unwrap(),
            ..Default::default()
        })
    };
    let delegated = ScSpecUdtUnionCaseV0::TupleV0(ScSpecUdtUnionCaseTupleV0 {
        name: "Delegated".try_into().unwrap(),
        type_: vec![T::Address].try_into().unwrap(),
        ..Default::default()
    });
    vec![
        structure(
            "AccountSnapshot",
            vec![
                ("address", T::Address),
                ("balance", T::I128),
                ("frozen", T::I128),
            ],
        ),
        ScSpecEntry::UdtUnionV0(ScSpecUdtUnionV0 {
            name: "TransferKind".try_into().unwrap(),
            cases: vec![void("Standard"), delegated, void("Forced")]
                .try_into()
                .unwrap(),
            ..Default::default()
        }),
        procedure(
            "transferred",
            vec![
                ("from", snapshot.clone()),
                ("to", snapshot.clone()),
                ("amount", T::I128),
                ("kind", user_type("TransferKind").unwrap()),
                ("token", T::Address),
            ],
        ),
        procedure(
            "created",
            vec![
                ("to", snapshot.clone()),
                ("amount", T::I128),
                ("token", T::Address),
            ],
        ),
        procedure(
            "destroyed",
            vec![
                ("from", snapshot),
                ("amount", T::I128),
                ("token", T::Address),
            ],
        ),
    ]
}

#[test]
fn only_minimum_compliance_excludes_management() {
    let spec = Spec::new(hooks());
    let report = spec.analyze_interface(SEP57.minimum.compliance.latest());
    assert!(report.matches, "{report:?}");
    assert!(!spec.matches_interface(SEP57.reference.compliance.latest()));
    assert!(spec.matches_interface(SEP57.minimum.compliance.version("0.3.0").unwrap()))
}

#[test]
fn minimum_compliance_needs_snapshot() {
    let mut entries = hooks();
    entries.remove(0);
    assert!(!Spec::new(entries).matches_interface(SEP57.minimum.compliance.latest()))
}

#[test]
fn minimum_compliance_needs_kind() {
    let mut entries = hooks();
    entries.remove(1);
    assert!(!Spec::new(entries).matches_interface(SEP57.minimum.compliance.latest()))
}

#[test]
fn minimum_compliance_needs_transferred() {
    let mut entries = hooks();
    entries.remove(2);
    assert!(!Spec::new(entries).matches_interface(SEP57.minimum.compliance.latest()))
}

#[test]
fn minimum_compliance_needs_created() {
    let mut entries = hooks();
    entries.remove(3);
    assert!(!Spec::new(entries).matches_interface(SEP57.minimum.compliance.latest()))
}

#[test]
fn minimum_compliance_needs_destroyed() {
    let mut entries = hooks();
    entries.remove(4);
    assert!(!Spec::new(entries).matches_interface(SEP57.minimum.compliance.latest()))
}

#[test]
fn conflicting_burn_arity() {
    let spec = Spec::from_wasm(OFFICIAL).unwrap();
    let report = spec.analyze_interface(SEP57.latest());
    assert!(!report.matches);
    let burn = report
        .incompatible_functions
        .iter()
        .find(|f| f.name == "burn")
        .unwrap();
    assert_eq!(
        burn.differences[0],
        Difference {
            path: "inputs.length".into(),
            expected: Some(json!(3)),
            actual: Some(json!(2))
        }
    )
}

#[test]
fn token_extensions_are_additive() {
    let spec = Spec::from_wasm(OFFICIAL).unwrap();
    let analysis = spec.analyze_interface(SEP41.latest());
    assert!(analysis.matches, "{analysis:?}");
    assert!(
        analysis
            .additional_functions
            .contains(&"mint_with_reference".into())
    );
    assert!(!spec.matches_interface(SEP41.version("0.1.0").unwrap()))
}

#[test]
fn function_differences_follow_signature_order() {
    let required = standard(
        vec![
            Function::new("check")
                .input("id", T::U64)
                .input("flag", T::Bool)
                .output(T::Bool)
                .output(T::U32),
            Function::new("absent"),
        ],
        vec![],
    );
    let spec = Spec::new([
        method("check", vec![("different", T::I64)], T::String),
        procedure("additional", vec![]),
    ]);
    let report = spec.analyze_interface(&required);
    assert!(!report.matches);
    assert_eq!(report.missing_functions, ["absent"]);
    assert_eq!(report.additional_functions, ["additional"]);
    let problem = &report.incompatible_functions[0];
    assert_eq!(problem.name, "check");
    assert_eq!(
        problem
            .differences
            .iter()
            .map(|d| d.path.as_str())
            .collect::<Vec<_>>(),
        [
            "inputs.length",
            "inputs[0].name",
            "inputs[0].type",
            "outputs.length",
            "outputs[0]"
        ]
    )
}

#[test]
fn missing_user_type() {
    let contract = standard(vec![], vec![UserType::structure("Missing", [])]);
    let report = Spec::default().analyze_interface(&contract);
    assert_eq!(
        report.missing_types,
        [TypeId {
            name: "Missing".into(),
            kind: TypeKind::Struct
        }]
    );
    assert!(!report.matches)
}

#[test]
fn nested_field_difference() {
    let required = standard(
        vec![],
        vec![UserType::structure(
            "Shape",
            [("one", T::U32), ("two", T::Bool)],
        )],
    );
    let spec = Spec::new([
        structure(
            "Shape",
            vec![("one", T::U64), ("three", T::String), ("four", T::Bool)],
        ),
        schemas::code(),
    ]);
    let report = spec.analyze_interface(&required);
    assert!(!report.matches);
    let problem = &report.incompatible_types[0];
    assert_eq!(problem.differences[0].path, "definition.fields.length");
    assert_eq!(problem.differences[1].path, "definition.fields[0].type");
    assert_eq!(report.additional_types[0].kind, TypeKind::Enum)
}

#[test]
fn wrong_type_kind() {
    let required = standard(vec![], vec![UserType::structure("Kind", [])]);
    let spec = Spec::new([choice("Kind", vec![T::U32])]);
    let report = spec.analyze_interface(&required);
    assert_eq!(
        report.incompatible_types[0].differences,
        [Difference {
            path: "kind".into(),
            expected: Some(json!("struct")),
            actual: Some(json!("union"))
        }]
    )
}

#[test]
fn absent_object_keys_are_not_null() {
    let required = standard(
        vec![],
        vec![UserType {
            kind: TypeKind::Struct,
            name: "Shape".into(),
            definition: json!({"name":"Shape","expectedOnly":null}),
        }],
    );
    let spec = Spec::new([structure("Shape", vec![])]);
    let report = spec.analyze_interface(&required);
    assert_eq!(
        json!(report)["incompatibleTypes"][0]["differences"],
        json!([{"path":"definition.expectedOnly","expected":null},{"path":"definition.fields","actual":[]}])
    )
}
fn constrained() -> StandardProvider {
    let token = Requirement::variable("token-id", [T::U64, T::U128]);
    standard(
        vec![
            Function::new("owner_of").input("token_id", token.clone()),
            Function::new("transfer").input("token_id", token),
        ],
        vec![],
    )
}

#[test]
fn same_variable_consistently_bound() {
    let spec = Spec::new([
        procedure("owner_of", vec![("token_id", T::U64)]),
        procedure("transfer", vec![("token_id", T::U64)]),
    ]);
    assert!(spec.matches_interface(&constrained()))
}

#[test]
fn allowed_but_inconsistent_width() {
    let spec = Spec::new([
        procedure("owner_of", vec![("token_id", T::U64)]),
        procedure("transfer", vec![("token_id", T::U128)]),
    ]);
    assert_eq!(
        spec.analyze_interface(&constrained())
            .incompatible_functions[0]
            .differences[0]
            .expected,
        Some(json!("u64"))
    )
}

#[test]
fn signed_token_id() {
    let spec = Spec::new([
        procedure("owner_of", vec![("token_id", T::I64)]),
        procedure("transfer", vec![("token_id", T::I64)]),
    ]);
    assert_eq!(
        spec.analyze_interface(&constrained())
            .incompatible_functions[0]
            .differences[0]
            .expected,
        Some(json!({"variable":"token-id","allowed_types":["u64","u128"]}))
    )
}

#[test]
fn docs_and_lib_are_omitted_recursively() {
    assert_eq!(
        normalize(json!({"doc":"x","lib":"y","keep":[true,null,1,{"doc":"","lib":"","a":1}]})),
        json!({"keep":[true,null,1,{"a":1}]})
    );
    assert!(UserType::from_entry(&procedure("test", vec![])).is_none())
}

#[test]
fn custom_result_tuple_and_enum() {
    let ty = result(tuple(vec![T::I32, T::I64]).unwrap(), T::Error);
    let provider = standard(
        vec![Function::new("get").output(ty.clone())],
        vec![UserType::enumeration("Status", [("Ready", 10)])],
    );
    let spec = Spec::new([method("get", vec![], ty), schemas::code()]);
    assert!(spec.matches_interface(&provider));
    assert_eq!(
        serde_json::from_value::<StandardProvider>(json!(&provider)).unwrap(),
        provider
    )
}

#[test]
fn error_type_kind() {
    let ty = UserType::from_entry(&contract_error()).unwrap();
    assert_eq!(ty.kind, TypeKind::ErrorEnum);
    assert_eq!(ty.definition["cases"][0]["value"], 7)
}

#[test]
fn current_catalog_registry() {
    assert_eq!(
        [
            SEP40.latest().sep,
            SEP41.latest().sep,
            SEP44.latest().sep,
            SEP50.latest().sep,
            SEP56.latest().sep,
            SEP57.latest().sep
        ],
        [40, 41, 44, 50, 56, 57]
    );
    assert_eq!(SEP57.latest().interface.id, "rwa-token")
}

#[test]
fn historical_versions() {
    assert_eq!(SEP41.versions().count(), 8);
    assert!(SEP41.version("9.9.9").is_none());
    assert_ne!(
        SEP41.version("0.1.0").unwrap().interface,
        SEP41.version("0.2.0").unwrap().interface
    );
    assert_ne!(
        SEP41.version("0.3.0").unwrap().interface,
        SEP41.version("0.4.0").unwrap().interface
    );
    assert_eq!(
        SEP57.version("0.3.0").unwrap().interface,
        SEP57.latest().interface
    )
}

#[test]
fn price_feed_catalog_matches_deno() {
    assert_eq!(json!(&*SEP40), oracle()["SEP40"])
}

#[test]
fn token_catalog_matches_deno() {
    assert_eq!(json!(&*SEP41), oracle()["SEP41"])
}

#[test]
fn memo_catalog_matches_deno() {
    assert_eq!(json!(&*SEP44), oracle()["SEP44"])
}

#[test]
fn nft_catalog_matches_deno() {
    assert_eq!(json!(&*SEP50), oracle()["SEP50"])
}

#[test]
fn vault_catalog_matches_deno() {
    assert_eq!(json!(&*SEP56), oracle()["SEP56"])
}

#[test]
fn rwa_catalog_matches_deno() {
    assert_eq!(json!(SEP57.reference.rwa_token), oracle()["rwaToken"])
}

#[test]
fn identity_catalog_matches_deno() {
    assert_eq!(
        json!(SEP57.reference.identity_verifier),
        oracle()["identityVerifier"]
    )
}

#[test]
fn compliance_catalog_matches_deno() {
    assert_eq!(json!(SEP57.reference.compliance), oracle()["compliance"])
}

#[test]
fn topics_catalog_matches_deno() {
    assert_eq!(
        json!(SEP57.reference.claim_topics_and_issuers),
        oracle()["claimTopicsAndIssuers"]
    )
}

#[test]
fn registry_catalog_matches_deno() {
    assert_eq!(
        json!(SEP57.reference.identity_registry_storage),
        oracle()["identityRegistryStorage"]
    )
}

#[test]
fn claims_catalog_matches_deno() {
    assert_eq!(
        json!(SEP57.reference.identity_claims),
        oracle()["identityClaims"]
    )
}

#[test]
fn issuer_catalog_matches_deno() {
    assert_eq!(json!(SEP57.reference.claim_issuer), oracle()["claimIssuer"])
}

#[test]
fn minimum_identity_catalog_matches_deno() {
    assert_eq!(
        json!(SEP57.minimum.identity_verifier),
        oracle()["minimumIdentity"]
    )
}

#[test]
fn minimum_compliance_catalog_matches_deno() {
    assert_eq!(
        json!(SEP57.minimum.compliance),
        oracle()["minimumCompliance"]
    )
}

#[test]
fn every_claim_field_is_checked() {
    let mut entries = Spec::from_wasm(CLAIMS).unwrap().entries().to_vec();
    let structure = entries
        .iter_mut()
        .find_map(|e| match e {
            ScSpecEntry::UdtStructV0(s) if s.name.as_slice() == b"Claim" => Some(s),
            _ => None,
        })
        .unwrap();
    assert_eq!(structure.fields.len(), 6);
    structure.fields.iter_mut().last().unwrap().type_ = T::Symbol;
    let r = Spec::new(entries).analyze_interface(SEP57.reference.identity_claims.latest());
    assert_eq!(
        r.incompatible_types[0].differences[0].path,
        "definition.fields[5].type"
    )
}
fn claims_wasm() -> Vec<u8> {
    let mut bytes = OFFICIAL.to_vec();
    let meta = wire::encode(&ScMetaEntry::ScMetaV0(ScMetaV0 {
        key: "sep".try_into().unwrap(),
        val: "50,50".try_into().unwrap(),
    }))
    .unwrap();
    bytes.extend([0, (meta.len() + 15) as u8, 14]);
    bytes.extend(b"contractmetav0");
    bytes.extend(meta);
    bytes
}

#[test]
fn duplicate_claims_preserved_independently_of_matches() {
    let r = inspect_standards(
        &claims_wasm(),
        &[SEP50.latest(), SEP41.latest(), SEP50.latest()],
    )
    .unwrap();
    assert!(r[0].claim.declared);
    assert_eq!(r[0].claim.declarations.len(), 2);
    assert!(!r[0].interface.matches);
    assert_eq!(r[1].standard.sep, 41);
    assert!(r[1].interface.matches);
    assert_eq!(r[2], r[0])
}

#[test]
fn contract_inspects_same_bytes() {
    let bytes = claims_wasm();
    let c = client().wasm(&bytes);
    let providers = [SEP50.latest(), SEP41.latest()];
    let r = c.inspect_standards(&providers).unwrap();
    assert_eq!(r, inspect_standards(&bytes, &providers).unwrap());
    assert_eq!(r[1].interface, c.analyze_interface(providers[1]).unwrap());
    assert!(c.claims_sep(50).unwrap())
}

#[test]
fn explicit_spec_without_local_wasm() {
    let c = client()
        .contract(id())
        .with_spec(Spec::from_wasm(OFFICIAL).unwrap());
    assert!(c.matches_interface(SEP41.latest()).unwrap());
    assert!(
        c.inspect_standards(&[SEP41.latest()])
            .unwrap_err()
            .is(CONTR_005)
    )
}

#[test]
fn independent_rust_claims_wasm() {
    let spec = Spec::from_wasm(CLAIMS).unwrap();
    let a = spec.analyze_interface(SEP57.reference.identity_claims.latest());
    assert!(a.matches, "{a:?}")
}

#[test]
fn invalid_module_precedes_spec_inspection() {
    assert!(inspect_standards(&[0], &[]).unwrap_err().is(CONTR_016))
}

#[test]
fn missing_spec_after_valid_metadata() {
    assert!(
        inspect_standards(b"\0asm\x01\0\0\0", &[])
            .unwrap_err()
            .is(CONTR_007)
    )
}

#[test]
fn interface_needs_local_bytes_or_explicit_spec() {
    assert!(
        client()
            .contract(id())
            .matches_interface(SEP41.latest())
            .unwrap_err()
            .is(CONTR_005)
    )
}
