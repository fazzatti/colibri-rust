use super::*;
#[test]
fn valid_module_builds_an_index() {
    let modules = BTreeMap::from([("client", "pub struct ObjectClient;".into())]);
    let mut plan = GeneratedBindings::default();
    let opts = GenerateBindingsOptions {
        client_name: "ObjectClient".into(),
        ..Default::default()
    };
    finish(&mut plan, &opts, modules).unwrap();
    assert!(plan.files["mod.rs"].contains("pub use self::client::ObjectClient;"));
}
#[test]
fn valid_cargo_package_exports_its_generated_client() {
    let modules = BTreeMap::from([("client", "pub struct Wallet;".into())]);
    let mut plan = GeneratedBindings::default();
    let opts = GenerateBindingsOptions {
        client_name: "Wallet".into(),
        output: Output::Package,
        package_name: Some("wallet".into()),
        ..Default::default()
    };
    finish(&mut plan, &opts, modules).unwrap();
    assert!(plan.files["src/generated/mod.rs"].contains("pub use self::client::Wallet;"));
    assert!(plan.scaffold.contains_key("Cargo.toml"));
}
#[test]
fn malformed_module_does_not_escape_the_renderer() {
    let modules = BTreeMap::from([("client", "pub struct {".to_string())]);
    let mut plan = GeneratedBindings::default();
    assert!(
        finish(&mut plan, &Default::default(), modules)
            .unwrap_err()
            .is(CBG_002)
    );
    assert!(plan.files.is_empty());
}
#[test]
fn malformed_export_is_rejected() {
    let mut plan = GeneratedBindings::default();
    let opts = GenerateBindingsOptions {
        client_name: "let".into(),
        ..Default::default()
    };
    assert!(
        finish(&mut plan, &opts, Default::default())
            .unwrap_err()
            .is(CBG_002)
    );
    assert!(!plan.files.contains_key("mod.rs"));
}
