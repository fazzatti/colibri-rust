use super::*;
use serde_json::{Value, json};
fn pinned(dir: &str) -> std::collections::BTreeMap<String, String> {
    let dir = Path::new("../verification/generated").join(dir);
    fs::read_dir(dir)
        .unwrap()
        .map(|e| {
            let f = e.unwrap();
            (
                f.file_name().to_string_lossy().into_owned(),
                fs::read_to_string(f.path()).unwrap(),
            )
        })
        .collect()
}
fn spec_from(name: &str) -> Spec {
    let path = Path::new("../verification/fixtures/contracts").join(format!("{name}.wasm"));
    Spec::from_wasm(&fs::read(path).unwrap()).unwrap()
}
fn reference() -> Value {
    serde_json::from_str(include_str!("bindings.json")).unwrap()
}

#[test]
fn default_conveniences_are_an_explicit_module() {
    let plan = generate_bindings(&demo(), &Default::default()).unwrap();
    assert!(plan.files["colibri.rs"].contains("pub use ::stellar_colibri::*;"));
    assert!(plan.files["mod.rs"].contains("pub mod colibri;"));
    assert_eq!(plan.files.len(), 7);
}

#[test]
fn explicit_conveniences_match_default() {
    let with = GenerateBindingsOptions {
        include_colibri: true,
        ..Default::default()
    };
    assert_eq!(
        generate_bindings(&demo(), &with).unwrap(),
        generate_bindings(&demo(), &Default::default()).unwrap()
    );
}

#[test]
fn files_without_conveniences_retain_client() {
    let opts = GenerateBindingsOptions {
        include_colibri: false,
        ..Default::default()
    };
    let plan = generate_bindings(&demo(), &opts).unwrap();
    assert!(!plan.files.contains_key("colibri.rs"));
    assert!(!plan.files["mod.rs"].contains("pub mod colibri"));
    assert!(plan.files["mod.rs"].contains("ContractClient"));
}

#[test]
fn package_without_conveniences() {
    let plan = generate_bindings(
        &demo(),
        &GenerateBindingsOptions {
            include_colibri: false,
            ..package()
        },
    )
    .unwrap();
    assert!(!plan.files.contains_key("src/generated/colibri.rs"));
    assert!(!plan.files["src/generated/mod.rs"].contains("pub mod colibri"));
}

#[test]
fn convenience_names_do_not_occupy_client_names() {
    let plan = generate_bindings(
        &demo(),
        &GenerateBindingsOptions {
            client_name: "Contract".into(),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(plan.files["client.rs"].contains("pub struct Contract"));
    assert!(plan.files["client.rs"].contains("pub contract: sdk::Contract"));
    assert!(plan.files["colibri.rs"].contains("::stellar_colibri::*"));
}

#[test]
fn crate_exposes_conveniences_as_nested_module() {
    let plan = generate_bindings(&demo(), &package()).unwrap();
    assert!(plan.files.contains_key("src/generated/colibri.rs"));
    assert!(plan.scaffold["src/lib.rs"].contains("pub use generated::*;"));
}

#[test]
fn colliding_client_and_abi_names_stay_independent() {
    let options = GenerateBindingsOptions {
        client_name: "CounterSummary".into(),
        ..Default::default()
    };
    let plan = generate_bindings(&demo(), &options).unwrap();
    assert!(plan.files["types.rs"].contains("pub struct CounterSummary"));
    assert!(plan.files["client.rs"].contains("pub struct CounterSummary"));
    assert!(plan.files["methods.rs"].contains("super::types::CounterSummary"));
}

#[test]
fn renderer_validates_client_before_inspecting_spec() {
    let opts = GenerateBindingsOptions {
        client_name: "type".into(),
        ..Default::default()
    };
    assert!(generate_bindings(&demo(), &opts).unwrap_err().is(CBG_001));
}

#[test]
fn generated_manifest_contains_only_the_runtime() {
    let plan = generate_bindings(&demo(), &package()).unwrap();
    let deps = plan.scaffold["Cargo.toml"]
        .split_once("[dependencies]\n")
        .unwrap()
        .1;
    assert_eq!(
        deps,
        format!("stellar-colibri = {:?}\n", env!("CARGO_PKG_VERSION"))
    );
    assert!(plan.scaffold["Cargo.toml"].contains("name = \"counter-client\""));
    assert!(plan.scaffold["README.md"].contains("use counter_client::Counter;"));
}

#[test]
fn deterministic_across_repeated_calls() {
    let first = generate_bindings(&demo(), &package()).unwrap();
    let second = generate_bindings(&demo(), &package()).unwrap();
    assert_eq!(first, second);
    assert!(first.files["src/generated/client.rs"].contains("with_errors"));
    assert!(first.files["src/generated/events.rs"].contains("CountChangedTopics"));
}

#[test]
fn no_default_file_provenance() {
    let plan = generate_bindings(&demo(), &Default::default()).unwrap();
    assert!(!plan.files["constants.rs"].contains("PROVENANCE_JSON"));
}

#[test]
fn no_default_package_provenance() {
    let plan = generate_bindings(&demo(), &package()).unwrap();
    assert!(!plan.files["src/generated/constants.rs"].contains("PROVENANCE_JSON"));
}

#[tokio::test]
async fn explicit_wasm_provenance() {
    let data = load_binding_source(BindingSource::Wasm(DEMO.to_owned()))
        .await
        .unwrap();
    let opts = GenerateBindingsOptions {
        provenance: Some(data.provenance),
        ..package()
    };
    let plan = generate_bindings(&data.spec, &opts).unwrap();
    let constants = &plan.files["src/generated/constants.rs"];
    assert!(constants.contains("PROVENANCE_JSON"));
    assert!(constants.contains(&hex::encode(wasm_hash().0)));
}

#[test]
fn separates_generated_files_and_editable_scaffold() {
    let plan = generate_bindings(&demo(), &package()).unwrap();
    assert!(plan.files.keys().all(|f| f.starts_with("src/generated/")));
    assert!(
        plan.files
            .values()
            .all(|file| file.starts_with(GENERATED_MARKER))
    );
    assert_eq!(plan.scaffold.len(), 3);
    assert!(plan.scaffold.contains_key("Cargo.toml"));
    assert!(plan.scaffold.contains_key("src/lib.rs"));
    assert!(plan.scaffold.contains_key("README.md"));
}

#[test]
fn token_abi_matches_deno_entries() {
    let token = spec_from("fungible_token_contract");
    assert_eq!(
        json!(token.to_base64().unwrap()),
        reference()["fungible_token_contract"]["entries"]
    );
    let opts = GenerateBindingsOptions {
        client_name: "Token".into(),
        ..Default::default()
    };
    let plan = generate_bindings(&token, &opts).unwrap();
    assert_eq!(plan.files, pinned("token"));
    assert!(plan.warnings.iter().any(|s| s.contains("Metadata")));
}

#[test]
fn errors_contract_matches_deno_entries() {
    let errors = spec_from("errors_contract");
    assert_eq!(
        json!(errors.to_base64().unwrap()),
        reference()["errors_contract"]["entries"]
    );
    let opts = GenerateBindingsOptions {
        client_name: "Errors".into(),
        include_colibri: false,
        ..Default::default()
    };
    let plan = generate_bindings(&errors, &opts).unwrap();
    assert_eq!(plan.files, pinned("errors"));
}

#[test]
fn native_types_match_deno_entries() {
    let types = spec_from("types_harness");
    assert_eq!(
        json!(types.to_base64().unwrap()),
        reference()["types_harness"]["entries"]
    );
    let opts = GenerateBindingsOptions {
        client_name: "Types".into(),
        include_colibri: false,
        ..Default::default()
    };
    assert_eq!(
        generate_bindings(&types, &opts).unwrap().files,
        pinned("types")
    );
}

#[test]
fn sep41_abi_matches_deno_entries() {
    let token = spec_from("sep41_token_contract");
    assert_eq!(
        json!(token.to_base64().unwrap()),
        reference()["sep41_token_contract"]["entries"]
    );
    let opts = GenerateBindingsOptions {
        client_name: "Sep41Token".into(),
        ..Default::default()
    };
    assert_eq!(
        generate_bindings(&token, &opts).unwrap().files,
        pinned("sep41")
    );
}

#[test]
fn demo_is_current_and_agrees_with_deno_abi() {
    assert_eq!(
        json!(demo().to_base64().unwrap()),
        reference()["bindings_demo_contract"]["entries"]
    );
    let opts = GenerateBindingsOptions {
        client_name: "Counter".into(),
        ..Default::default()
    };
    let plan = generate_bindings(&demo(), &opts).unwrap();
    assert_eq!(plan.files, pinned("demo"));
}

#[test]
fn typed_provenance_json_round_trip_preserves_native_snapshot() {
    let raw = r#"{"kind":"hash","wasmHash":"a\"b\n[]{}","snapshot":{"wasmHash":"0000000000000000000000000000000000000000000000000000000000000000","observedAtLedger":9,"executable":{"wasm":"0000000000000000000000000000000000000000000000000000000000000000"}}}"#;
    let provenance: BindingProvenance = serde_json::from_str(raw).unwrap();
    let opts = GenerateBindingsOptions {
        provenance: Some(provenance.clone()),
        ..Default::default()
    };
    let plan = generate_bindings(&demo(), &opts).unwrap();
    let file = syn::parse_file(&plan.files["constants.rs"]).unwrap();
    let lit = file
        .items
        .iter()
        .find_map(|item| {
            let syn::Item::Const(c) = item else {
                return None;
            };
            if c.ident != "PROVENANCE_JSON" {
                return None;
            }
            let syn::Expr::Lit(literal) = c.expr.as_ref() else {
                return None;
            };
            let syn::Lit::Str(text) = &literal.lit else {
                return None;
            };
            Some(text.value())
        })
        .unwrap();
    assert_eq!(
        serde_json::from_str::<BindingProvenance>(&lit).unwrap(),
        provenance
    );
}

#[test]
fn collision_warnings_include_preserved_wire_names() {
    let spec = Spec::new([function("deploy"), function("transfer")]);
    let plan = generate_bindings(&spec, &Default::default()).unwrap();
    assert!(plan.warnings[0].contains("deploy_method"));
    assert!(plan.files["methods.rs"].contains("DEPLOY_METHOD: &str = \"deploy\""));
}

#[test]
fn empty_contract_still_constructs_a_client() {
    let plan = generate_bindings(&Spec::default(), &Default::default()).unwrap();
    assert_eq!(plan.files["events.rs"].trim_end(), GENERATED_MARKER);
    assert_eq!(plan.files["types.rs"].trim_end(), GENERATED_MARKER);
    assert_eq!(plan.files["methods.rs"].trim_end(), GENERATED_MARKER);
    assert!(plan.files["client.rs"].contains("pub fn from_contract"));
}

#[test]
fn protocol28_client_is_current_and_matches_deno() {
    let p = spec_from("protocol_28_compatibility_contract");
    assert_eq!(
        json!(p.to_base64().unwrap()),
        reference()["protocol_28_compatibility_contract"]["entries"]
    );
    let opts = GenerateBindingsOptions {
        client_name: "Protocol28".into(),
        ..Default::default()
    };
    assert_eq!(
        generate_bindings(&p, &opts).unwrap().files,
        pinned("protocol28")
    );
}
