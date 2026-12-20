use super::*;
const BINARY: &str = env!("CARGO_BIN_EXE_colibri-bindgen");

#[test]
fn help_on_default_terminal() {
    let output = Command::new(BINARY).arg("--help").output().unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), CLI_HELP);
}

#[tokio::test]
async fn help_does_not_prompt() {
    let mut io = Wizard::new(&[]);
    assert!(
        run_cli(&args(&["--help"]), &mut io)
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(io.messages, [CLI_HELP]);
    assert!(io.questions.is_empty());
}

#[tokio::test]
async fn removed_after_preflight() {
    let temp = tempfile::tempdir().unwrap();
    let input = temp.path().join("test.wasm");
    let out = temp.path().join("out");
    fs::copy(wasm(), &input).unwrap();
    let mut io = Wizard::default();
    let flags = parse_cli_args(&args(&[
        "--wasm",
        input.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]))
    .unwrap();
    let config = resolve_cli_options(&flags, &mut io).unwrap();
    fs::remove_file(input).unwrap();
    assert!(
        generate_from_options(config, &mut io)
            .await
            .unwrap_err()
            .is(CBG_003)
    );
    assert!(!out.exists());
}

#[tokio::test]
async fn local_wasm_exports_module() {
    let temp = tempfile::tempdir().unwrap();
    let mut io = Wizard::default();
    let output = run_cli(
        &args(&[
            "--wasm",
            wasm(),
            "--out",
            temp.path().to_str().unwrap(),
            "--include-provenance",
        ]),
        &mut io,
    )
    .await
    .unwrap()
    .unwrap();
    assert!(output.written.contains(&"mod.rs".into()));
    assert!(temp.path().join("colibri.rs").exists());
    assert!(
        fs::read_to_string(temp.path().join("constants.rs"))
            .unwrap()
            .contains("PROVENANCE_JSON")
    );
    assert!(io.messages.last().unwrap().contains("BindingsDemoContract"));
}

#[test]
fn executable_generates_client() {
    let temp = tempfile::tempdir().unwrap();
    let out = Command::new(BINARY)
        .args([
            "--wasm",
            wasm(),
            "--out",
            temp.path().to_str().unwrap(),
            "--client-name",
            "Counter",
            "--non-interactive",
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .contains("Generated Counter")
    );
    let generated = fs::read_to_string(temp.path().join("client.rs")).unwrap();
    assert_eq!(
        generated,
        include_str!("../../../verification/generated/demo/client.rs")
    );
}

#[test]
fn executable_invalid_source() {
    let out = Command::new(BINARY)
        .args(["--wasm", "missing.wasm"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8(out.stderr).unwrap().contains("CBG_001"));
}

#[tokio::test]
async fn malformed_wasm_writes_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let input = temp.path().join("bad.wasm");
    let out = temp.path().join("out");
    fs::write(&input, b"not wasm").unwrap();
    let err = run_cli(
        &args(&[
            "--wasm",
            input.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ]),
        &mut Wizard::default(),
    )
    .await
    .unwrap_err();
    assert!(err.is(CBG_003));
    assert!(!out.exists());
}

#[tokio::test]
async fn abi_without_events_warns() {
    let temp = tempfile::tempdir().unwrap();
    let mut io = Wizard::default();
    let path = Path::new(wasm()).with_file_name("types_harness.wasm");
    run_cli(
        &args(&[
            "--wasm",
            path.to_str().unwrap(),
            "--out",
            temp.path().to_str().unwrap(),
        ]),
        &mut io,
    )
    .await
    .unwrap();
    assert!(io.messages[0].contains("no event declarations"));
}

#[tokio::test]
async fn existing_files_require_force() {
    let temp = tempfile::tempdir().unwrap();
    let flags = args(&["--wasm", wasm(), "--out", temp.path().to_str().unwrap()]);
    let mut io = Wizard::default();
    run_cli(&flags, &mut io).await.unwrap();
    let err = run_cli(&flags, &mut io).await.unwrap_err();
    assert!(err.is(CBG_004));
    assert!(err.message.contains("--force"));
}

#[tokio::test]
async fn omit_conveniences_from_module() {
    let temp = tempfile::tempdir().unwrap();
    run_cli(
        &args(&[
            "--wasm",
            wasm(),
            "--out",
            temp.path().to_str().unwrap(),
            "--no-colibri",
        ]),
        &mut Wizard::default(),
    )
    .await
    .unwrap();
    assert!(!temp.path().join("colibri.rs").exists());
    assert!(
        !fs::read_to_string(temp.path().join("mod.rs"))
            .unwrap()
            .contains("mod colibri")
    );
}

#[tokio::test]
async fn omit_conveniences_from_package() {
    let temp = tempfile::tempdir().unwrap();
    let flags = args(&[
        "--wasm",
        wasm(),
        "--out",
        temp.path().to_str().unwrap(),
        "--output",
        "package",
        "--package-name",
        "counter-client",
        "--no-colibri",
    ]);
    let out = run_cli(&flags, &mut Wizard::default())
        .await
        .unwrap()
        .unwrap();
    assert!(out.written.contains(&"Cargo.toml".into()));
    assert!(temp.path().join("src/generated/client.rs").exists());
    assert!(!temp.path().join("src/generated/colibri.rs").exists());
}

#[tokio::test]
async fn force_regeneration_keeps_scaffold() {
    let temp = tempfile::tempdir().unwrap();
    let mut io = Wizard::default();
    let flags = args(&[
        "--wasm",
        wasm(),
        "--out",
        temp.path().to_str().unwrap(),
        "--output",
        "package",
        "--package-name",
        "counter-client",
        "--force",
    ]);
    run_cli(&flags, &mut io).await.unwrap();
    let guide = temp.path().join("README.md");
    fs::write(&guide, "My custom guide").unwrap();
    let output = run_cli(&flags, &mut io).await.unwrap().unwrap();
    assert!(output.preserved.contains(&"README.md".into()));
    assert_eq!(fs::read_to_string(guide).unwrap(), "My custom guide");
}

#[tokio::test]
async fn generation_rejects_invalid_options_before_writes() {
    let temp = tempfile::tempdir().unwrap();
    let mut io = Wizard::default();
    let flags = parse_cli_args(&args(&[
        "--wasm",
        wasm(),
        "--out",
        temp.path().to_str().unwrap(),
    ]))
    .unwrap();
    let mut options = resolve_cli_options(&flags, &mut io).unwrap();
    options.generate.client_name = "Bad Name".into();
    assert!(
        generate_from_options(options, &mut io)
            .await
            .unwrap_err()
            .is(CBG_001)
    );
    assert_eq!(temp.path().read_dir().unwrap().count(), 0);
}

#[test]
fn cli_constructs_contract_loader() {
    let key = id();
    let source = CliSource::Contract {
        network: NetworkConfig::testnet(),
        id: key.parse().unwrap(),
    };
    let BindingSource::Contract { id, .. } = source.load().unwrap() else {
        panic!()
    };
    assert_eq!(id.to_string(), key);
}

#[test]
fn cli_constructs_hash_loader() {
    let expected = Hash([8; 32]);
    let source = CliSource::Hash {
        network: NetworkConfig::testnet(),
        hash: expected.clone(),
    };
    let BindingSource::Hash { hash, .. } = source.load().unwrap() else {
        panic!()
    };
    assert_eq!(hash, expected);
}
