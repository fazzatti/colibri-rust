use super::*;
use ScSpecTypeDef as T;
use stellar_colibri::spec::{map, option, result, tuple, user_type, vector};

fn structure(name: &str, fields: Vec<(&str, T)>) -> ScSpecEntry {
    ScSpecEntry::UdtStructV0(ScSpecUdtStructV0 {
        name: name.try_into().unwrap(),
        fields: fields
            .into_iter()
            .map(|(name, type_)| ScSpecUdtStructFieldV0 {
                name: name.try_into().unwrap(),
                type_,
                ..Default::default()
            })
            .collect::<Vec<_>>()
            .try_into()
            .unwrap(),
        ..Default::default()
    })
}
fn variant(name: &str, items: Vec<T>) -> ScSpecUdtUnionCaseV0 {
    ScSpecUdtUnionCaseV0::TupleV0(ScSpecUdtUnionCaseTupleV0 {
        name: name.try_into().unwrap(),
        type_: items.try_into().unwrap(),
        ..Default::default()
    })
}
fn union(cases: Vec<ScSpecUdtUnionCaseV0>) -> ScSpecEntry {
    ScSpecEntry::UdtUnionV0(ScSpecUdtUnionV0 {
        name: "Branch".try_into().unwrap(),
        cases: cases.try_into().unwrap(),
        ..Default::default()
    })
}
fn enumeration(cases: &[(&str, u32)]) -> ScSpecEntry {
    ScSpecEntry::UdtEnumV0(ScSpecUdtEnumV0 {
        name: "Status".try_into().unwrap(),
        cases: cases
            .iter()
            .map(|(key, value)| ScSpecUdtEnumCaseV0 {
                name: (*key).try_into().unwrap(),
                value: *value,
                ..Default::default()
            })
            .collect::<Vec<_>>()
            .try_into()
            .unwrap(),
        ..Default::default()
    })
}
fn udt(name: &str) -> T {
    user_type(name).unwrap()
}
fn event(name: &str) -> ScSpecEntry {
    ScSpecEntry::EventV0(ScSpecEventV0 {
        name: name.try_into().unwrap(),
        data_format: ScSpecEventDataFormat::Map,
        ..Default::default()
    })
}

#[test]
fn serialization_depth_checked_before_native_render() {
    let mut ty = T::Bool;
    for _ in 0..90 {
        ty = option(ty);
    }
    let spec = Spec::new([method("too_deep", vec![("value", ty)], None)]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn invalid_input_type() {
    let spec = Spec::new([method("bad", vec![("x", udt("DoesNotExist"))], None)]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn ambiguous_method_argument_is_not_guessed() {
    let spec = Spec::new([
        structure("Account", vec![]),
        structure("Account", vec![("x", T::U32)]),
        method("set", vec![("account", udt("Account"))], None),
    ]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn duplicate_input_field_after_case_normalization() {
    let spec = Spec::new([method(
        "duplicate",
        vec![("fieldID", T::U32), ("field_id", T::Bool)],
        None,
    )]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn validates_native_event_shape() {
    let spec = Spec::new([ScSpecEntry::EventV0(ScSpecEventV0 {
        name: "Changed".try_into().unwrap(),
        data_format: ScSpecEventDataFormat::SingleValue,
        ..Default::default()
    })]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn rejects_invalid_abi_type_utf8() {
    let spec = Spec::new([ScSpecEntry::UdtStructV0(ScSpecUdtStructV0 {
        name: vec![255].try_into().unwrap(),
        ..Default::default()
    })]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn rejects_empty_custom_name() {
    let spec = Spec::new([structure("", vec![])]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn multiple_events_preserve_occurrence_and_topic_type() {
    let spec = Spec::new([event("Update"), event("Update")]);
    let plan = generate_bindings(&spec, &Default::default()).unwrap();
    let code = &plan.files["events.rs"];
    assert!(code.contains("struct UpdateValue"));
    assert!(code.contains("const OCCURRENCE: usize = 1"));
    assert!(code.contains("struct UpdateValueTopics"));
    assert!(plan.warnings.iter().any(|s| s.contains("occurrence 1")));
}

#[test]
fn preserves_paragraphs_as_plain_text() {
    let doc = "Paragraph one.\n\nParagraph two.";
    let spec = Spec::new([ScSpecEntry::FunctionV0(ScSpecFunctionV0 {
        name: "plain".try_into().unwrap(),
        doc: doc.try_into().unwrap(),
        ..Default::default()
    })]);
    let code = &generate_bindings(&spec, &Default::default()).unwrap().files["client.rs"];
    assert!(code.contains("Paragraph one.\n    ///\n"));
    assert!(code.contains("Paragraph two."));
}

#[test]
fn composed_result_uses_abi_result_at_each_wire_level() {
    let ty = result(T::U32, T::Error);
    let spec = Spec::new([method(
        "run",
        vec![("values", vector(ty.clone()))],
        Some(ty),
    )]);
    let m = &generate_bindings(&spec, &Default::default()).unwrap().files["methods.rs"];
    assert!(m.contains("Vec<sdk::values::AbiResult<u32, sdk::xdr::ScError>>"));
    assert!(m.contains("type Output = sdk::values::AbiResult<u32, sdk::xdr::ScError>"));
}

#[test]
fn unknown_result_reference_rejected() {
    let spec = Spec::new([method("run", vec![], Some(udt("Missing")))]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn unknown_left_map_descriptor_rejected() {
    let spec = Spec::new([method("run", vec![], Some(map(udt("Missing"), T::U32)))]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn forward_and_recursive_structs_use_indirection_only_where_needed() {
    let spec = Spec::new([
        structure(
            "Node",
            vec![
                ("next", option(udt("Node"))),
                ("children", vector(udt("Node"))),
                ("data", udt("Info")),
            ],
        ),
        structure("Info", vec![("id", T::U32)]),
    ]);
    let plan = generate_bindings(&spec, &Default::default()).unwrap();
    let code = &plan.files["types.rs"];
    assert!(code.contains("Option<Box<super::types::Node>>"));
    assert!(code.contains("Vec<super::types::Node>"));
    assert!(code.contains("pub data: super::types::Info"));
    assert_eq!(code.matches("pub next:").count(), 1);
}

#[test]
fn mutually_recursive_union_boxed() {
    let pair = tuple(vec![udt("Branch"), T::I32]).unwrap();
    let spec = Spec::new([
        structure("Node", vec![("entry", result(pair, T::Error))]),
        union(vec![variant("Nested", vec![udt("Node"), T::Symbol])]),
    ]);
    let code = &generate_bindings(&spec, &Default::default()).unwrap().files["types.rs"];
    assert!(code.contains("Nested(Box<super::types::Node>, sdk::Symbol)"));
    assert!(code.contains("Box<super::types::Branch>"));
}

#[test]
fn unrelated_recursion_does_not_cause_infinite_traversal() {
    let spec = Spec::new([
        structure("Root", vec![("child", udt("Child"))]),
        structure("Child", vec![("items", option(udt("Child")))]),
    ]);
    let types = &generate_bindings(&spec, &Default::default()).unwrap().files["types.rs"];
    assert!(types.contains("child: super::types::Child"));
}

#[test]
fn empty_union_rejected() {
    assert!(
        generate_bindings(&Spec::new([union(vec![])]), &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn unknown_union_payload_type() {
    let spec = Spec::new([union(vec![variant("Some", vec![udt("Missing")])])]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn normalized_union_collision() {
    let spec = Spec::new([union(vec![
        variant("someData", vec![]),
        variant("some_data", vec![]),
    ])]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn enum_case_cannot_shadow_value_conversion() {
    let spec = Spec::new([enumeration(&[("to_scval", 1)])]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn exact_enum_discriminants() {
    let spec = Spec::new([enumeration(&[("NOT_READY", 1), ("HTTPResponse", 61)])]);
    let types = &generate_bindings(&spec, &Default::default()).unwrap().files["types.rs"];
    assert!(types.contains("NotReady = 1"));
    assert!(types.contains("HttpResponse = 61"));
}

#[test]
fn duplicate_normalized_variant() {
    let spec = Spec::new([enumeration(&[("not_ready", 1), ("NotReady", 2)])]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn duplicate_discriminant() {
    let spec = Spec::new([enumeration(&[("First", 1), ("Second", 1)])]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn refuses_empty_enum() {
    assert!(
        generate_bindings(&Spec::new([enumeration(&[])]), &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn invalid_enum_label() {
    let spec = Spec::new([enumeration(&[("42", 1)])]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn errors_have_one_numeric_declaration_and_full_metadata() {
    let plan = generate_bindings(&demo(), &Default::default()).unwrap();
    assert_eq!(
        plan.files["types.rs"]
            .matches("pub enum CounterError")
            .count(),
        1
    );
    assert!(plan.files["methods.rs"].contains("super::types::CounterError"));
    assert!(plan.files["constants.rs"].contains("LimitExceeded"));
}

#[test]
fn duplicate_unreferenced_dependencies_keep_abi_and_report_warning() {
    let spec = Spec::new([
        structure("Metadata", vec![]),
        structure("Metadata", vec![("x", T::String)]),
    ]);
    let plan = generate_bindings(&spec, &Default::default()).unwrap();
    assert_eq!(
        plan.files["types.rs"]
            .matches("pub struct Metadata")
            .count(),
        1
    );
    assert!(plan.warnings[0].contains("Repeated ABI type Metadata"));
    assert!(plan.files["constants.rs"].contains(&spec.to_base64().unwrap()[1]));
}

#[test]
fn native_map_tuple_muxed_and_fixed_bytes_are_distinct() {
    let tuple = tuple(vec![T::MuxedAddress, T::BytesN(ScSpecTypeBytesN { n: 32 })]).unwrap();
    let s = Spec::new([method(
        "convert",
        vec![("map", map(T::U32, tuple))],
        Some(T::Error),
    )]);
    let code = &generate_bindings(&s, &Default::default()).unwrap().files["methods.rs"];
    assert!(code.contains("BTreeMap"));
    assert!(code.contains("[u8; 32]"));
    assert!(code.contains("MuxedAddress"));
}

#[test]
fn empty_tuple_is_not_void() {
    let spec = Spec::new([method("empty", vec![], Some(tuple(vec![]).unwrap()))]);
    assert!(
        generate_bindings(&spec, &Default::default()).unwrap().files["methods.rs"]
            .contains("EmptyTuple")
    );
}

#[test]
fn escapes_abi_documentation() {
    let raw = "*/\n#[cfg(windows)]\n<script>alert(0)</script>\n    ```rust\npanic!()\n```";
    let spec = Spec::new([ScSpecEntry::FunctionV0(ScSpecFunctionV0 {
        name: "echo".try_into().unwrap(),
        doc: raw.try_into().unwrap(),
        ..Default::default()
    })]);
    let code = &generate_bindings(&spec, &Default::default()).unwrap().files["methods.rs"];
    assert!(!code.contains("#[cfg"));
    assert!(!code.contains("<script>"));
    assert!(!code.contains("```rust"));
    syn::parse_file(code).unwrap();
}

#[test]
fn custom_type_normalization_and_reserved_name_disambiguation() {
    let s = Spec::new([
        structure("asset_info", vec![("type", T::Bool)]),
        structure("String", vec![]),
        structure("Result", vec![]),
    ]);
    let code = &generate_bindings(&s, &Default::default()).unwrap().files["types.rs"];
    assert!(code.contains("pub struct AssetInfo"));
    assert!(code.contains("pub type_: bool"));
    assert!(code.contains("pub struct StringValue"));
    assert!(code.contains("pub struct ResultValue"));
}

#[test]
fn numeric_fields_create_tuple_struct() {
    let s = Spec::new([structure("Pair", vec![("0", T::I128), ("1", T::Symbol)])]);
    let code = &generate_bindings(&s, &Default::default()).unwrap().files["types.rs"];
    assert!(code.contains("pub struct Pair(pub i128, pub sdk::Symbol)"));
    assert!(code.contains("exact_vector(value, 2)"));
}

#[test]
fn invalid_tuple_field_order() {
    let s = Spec::new([structure("Pair", vec![("1", T::U32), ("0", T::U32)])]);
    assert!(
        generate_bindings(&s, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn tuple_requires_declared_types() {
    let s = Spec::new([structure("Pair", vec![("0", udt("Missing"))])]);
    assert!(
        generate_bindings(&s, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn unknown_struct_member_type() {
    let s = Spec::new([structure("Pair", vec![("member", udt("Missing"))])]);
    assert!(
        generate_bindings(&s, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn constructor_only_spec_has_no_callable_methods() {
    let s = Spec::new([method("__constructor", vec![("owner", T::Address)], None)]);
    let plan = generate_bindings(&s, &Default::default()).unwrap();
    assert!(plan.files["methods.rs"].contains("struct ConstructorArgs"));
    assert!(!plan.files["methods.rs"].contains("MethodInput"));
    assert!(plan.files["client.rs"].contains("pub fn constructor("));
    assert!(plan.files["constants.rs"].contains("METHODS: &[&str] = &[]"));
}
#[test]
fn malformed_event_name() {
    let spec = Spec::new([event("invalid")]);
    let ScSpecEntry::EventV0(mut v) = spec.entries()[0].clone() else {
        panic!()
    };
    v.name = "42".try_into().unwrap();
    let bad = Spec::new([ScSpecEntry::EventV0(v)]);
    assert!(
        generate_bindings(&bad, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn missing_event_dependency() {
    let event = ScSpecEntry::EventV0(ScSpecEventV0 {
        name: "Delta".try_into().unwrap(),
        params: vec![ScSpecEventParamV0 {
            name: "from".try_into().unwrap(),
            type_: udt("Missing"),
            ..Default::default()
        }]
        .try_into()
        .unwrap(),
        data_format: ScSpecEventDataFormat::Map,
        ..Default::default()
    });
    assert!(
        generate_bindings(&Spec::new([event]), &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn invalid_struct_name_cannot_be_a_rust_type() {
    let spec = Spec::new([structure("Café", vec![])]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn unnamed_field_rejected() {
    let spec = Spec::new([structure("Account", vec![("", T::U32)])]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn underscores_without_a_word_rejected() {
    let spec = Spec::new([structure("Account", vec![("_", T::U32)])]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn invalid_numeric_tag() {
    let spec = Spec::new([enumeration(&[("with space", 1)])]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn invalid_union_label_with_payload() {
    let spec = Spec::new([union(vec![variant("bad label", vec![T::U32])])]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn invalid_union_label_for_unit_case() {
    let case = ScSpecUdtUnionCaseV0::VoidV0(ScSpecUdtUnionCaseVoidV0 {
        name: "not.valid".try_into().unwrap(),
        ..Default::default()
    });
    let spec = Spec::new([union(vec![case])]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}

#[test]
fn repeated_function_within_generation() {
    let spec = Spec::new([function("repeat"), function("repeat")]);
    assert!(
        generate_bindings(&spec, &Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
}
#[test]
fn duplicate_struct_field_after_normalization() {
    let spec = Spec::new([structure(
        "Account",
        vec![("ownerId", T::U32), ("owner_id", T::U32)],
    )]);
    let e = generate_bindings(&spec, &Default::default()).unwrap_err();
    assert!(e.message.contains("Duplicate normalized field"));
}
