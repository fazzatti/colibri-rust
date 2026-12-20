use super::*;

#[test]
fn uses_pascal_case_from_file_not_abi_members() {
    assert_eq!(
        default_client_name(Some("/a/b/token_vault-2.wasm")),
        "TokenVault2"
    );
    assert_eq!(
        default_client_name(Some("C:\\contracts\\DemoHTTP.WASM")),
        "DemoHttp"
    );
}

#[test]
fn falls_back_without_source() {
    assert_eq!(default_client_name(None), "ContractClient");
}

#[test]
fn unsuitable_file_stem() {
    assert_eq!(default_client_name(Some("/tmp/123.wasm")), "ContractClient");
}

#[test]
fn empty_file_stem() {
    assert_eq!(default_client_name(Some(".wasm")), "ContractClient");
}

#[test]
fn avoids_reserved_file_stem() {
    assert_eq!(default_client_name(Some("result.wasm")), "ContractClient");
}

#[test]
fn uses_extensionless_stem() {
    assert_eq!(default_client_name(Some("counter")), "Counter");
}

#[test]
fn rejects_injected_identifier() {
    assert!(
        validate_client_name("Counter;pub type X = ()")
            .unwrap_err()
            .is(CBG_001)
    );
}

#[test]
fn rejects_reserved_template_name() {
    assert!(validate_client_name("MethodInput").unwrap_err().is(CBG_001));
}

#[test]
fn rejects_rust_keyword() {
    assert!(validate_client_name("Self").unwrap_err().is(CBG_001));
}

#[test]
fn requires_pascal_case() {
    assert!(validate_client_name("counter").unwrap_err().is(CBG_001));
}

#[test]
fn rejects_invalid_crate_characters() {
    assert!(validate_package_name("foo.bar").unwrap_err().is(CBG_001));
}

#[test]
fn prevents_dependency_cycle() {
    assert!(
        validate_package_name("stellar-colibri")
            .unwrap_err()
            .is(CBG_001)
    );
}

#[test]
fn rejects_crate_name_starting_with_digit() {
    assert!(validate_package_name("123bad").unwrap_err().is(CBG_001));
}

#[test]
fn rejects_reserved_rust_package() {
    assert!(validate_package_name("type").unwrap_err().is(CBG_001));
}

#[test]
fn enforces_crate_name_limit() {
    assert!(
        validate_package_name(&"a".repeat(65))
            .unwrap_err()
            .is(CBG_001)
    );
}

#[test]
fn crate_preset_requires_valid_name() {
    let opts = GenerateBindingsOptions {
        package_name: None,
        ..package()
    };
    assert!(opts.validate().unwrap_err().is(CBG_001));
}

#[test]
fn modules_preset_rejects_package_name() {
    let opts = GenerateBindingsOptions {
        output: Output::Files,
        ..package()
    };
    assert!(opts.validate().unwrap_err().is(CBG_001));
}

#[test]
fn rejects_string_boolean() {
    let err = GenerateBindingsOptions::from_json(r#"{"includeColibri":"false"}"#).unwrap_err();
    assert!(err.is(CBG_001));
}

#[test]
fn rejects_unknown_output() {
    assert!(
        GenerateBindingsOptions::from_json(r#"{"output":"tar"}"#)
            .unwrap_err()
            .is(CBG_001)
    );
}

#[test]
fn validates_untyped_options() {
    let opts=GenerateBindingsOptions::from_json(r#"{"clientName":"V1Token","output":"package","packageName":"v1-token_client","includeColibri":false}"#).unwrap();
    opts.validate().unwrap();
    assert!(!opts.include_colibri);
}

#[test]
fn reserved_member_avoids_another_method_name() {
    let spec = Spec::new([function("read"), function("read_method")]);
    let methods = method_bindings(&spec).unwrap();
    assert_eq!(methods[0].method, "read_method_method");
    assert_eq!(methods[1].method, "read_method");
    assert!(methods[0].collision);
    assert!(!methods[1].collision);
}

#[test]
fn protects_public_client_fields_and_deployment() {
    let spec = Spec::new([
        function("contract"),
        function("deploy"),
        function("readPipe"),
        function("clone"),
    ]);
    let methods = method_bindings(&spec).unwrap();
    assert_eq!(methods[0].method, "contract_method");
    assert_eq!(methods[1].method, "deploy_method");
    assert_eq!(methods[2].method, "read_pipe_method");
    assert_eq!(methods[3].method, "clone_method");
}

#[test]
fn normalizes_acronyms_and_separators() {
    let spec = Spec::new([
        function("getHTTPStatus"),
        function("Set_Balance"),
        function("replyID"),
    ]);
    let methods = method_bindings(&spec).unwrap();
    assert_eq!(methods[0].method, "get_http_status");
    assert_eq!(methods[0].input, "GetHttpStatusArgs");
    assert_eq!(methods[1].method, "set_balance");
    assert_eq!(methods[2].constant, "REPLY_ID");
}

#[test]
fn escapes_keyword_and_numeric_prefix() {
    let spec = Spec::new([function("type"), function("42_items")]);
    let methods = method_bindings(&spec).unwrap();
    assert_eq!(methods[0].method, "type_");
    assert_eq!(methods[1].method, "_42_items");
    assert_eq!(methods[1].input, "Call42ItemsArgs");
}

#[test]
fn collisions_follow_spec_order() {
    let spec = Spec::new([function("readMe"), function("read_me"), function("ReadMe")]);
    let methods = method_bindings(&spec).unwrap();
    assert_eq!(methods[0].method, "read_me");
    assert_eq!(methods[1].method, "read_me_method");
    assert_eq!(methods[2].method, "read_me_method_method");
}

#[test]
fn constructor_omitted_from_method_map() {
    let spec = Spec::new([function("__constructor"), function("value")]);
    let methods = method_bindings(&spec).unwrap();
    assert_eq!(methods.len(), 1);
    assert_eq!(methods[0].name, "value");
}

#[test]
fn empty_contract_has_no_callable_members() {
    assert!(method_bindings(&Spec::default()).unwrap().is_empty());
}

#[test]
fn rejects_duplicate_abi_methods() {
    let spec = Spec::new([function("same"), function("same")]);
    assert!(method_bindings(&spec).unwrap_err().is(CBG_002));
}

#[test]
fn rejects_empty_name() {
    let spec = Spec::new([function("")]);
    assert!(method_bindings(&spec).unwrap_err().is(CBG_002));
}

#[test]
fn rejects_no_words() {
    let spec = Spec::new([function("___")]);
    assert!(method_bindings(&spec).unwrap_err().is(CBG_002));
}

#[test]
fn rejects_non_symbol_name() {
    let spec = Spec::new([function("not valid")]);
    assert!(method_bindings(&spec).unwrap_err().is(CBG_002));
}

#[test]
fn rejects_non_utf8_name() {
    let spec = Spec::new([ScSpecEntry::FunctionV0(ScSpecFunctionV0 {
        name: ScSymbol(vec![255].try_into().unwrap()),
        ..Default::default()
    })]);
    assert!(method_bindings(&spec).unwrap_err().is(CBG_002));
}
