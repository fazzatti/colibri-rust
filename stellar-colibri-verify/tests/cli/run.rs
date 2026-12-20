use super::*;

#[tokio::test]
async fn empty_invocation_prints_help() {
    let io = Io::standard();
    let exit = run_build_verification_cli_with(&[], io.clone(), &DefaultCliDependencies).await;
    assert_eq!(exit, Exit::Verified);
    assert_eq!(io.output(), BUILD_VERIFICATION_CLI_HELP);
}

#[tokio::test]
async fn short_help() {
    let io = Io::standard();
    let exit =
        run_build_verification_cli_with(&args(&["-h"]), io.clone(), &DefaultCliDependencies).await;
    assert_eq!(exit as u8, 0);
    assert!(io.output().contains("--external-ref-tag-base64"));
}

#[tokio::test]
async fn long_help() {
    let io = Io::standard();
    let exit =
        run_build_verification_cli_with(&args(&["--help"]), io.clone(), &DefaultCliDependencies)
            .await;
    assert_eq!(exit, Exit::Verified);
    assert!(io.output().contains("--allow-build-network"));
}

#[tokio::test]
async fn help_cannot_be_combined_with_any_flag() {
    let io = Io::standard();
    let exit = run_build_verification_cli_with(
        &args(&["-h", "--json"]),
        io.clone(),
        &DefaultCliDependencies,
    )
    .await;
    assert_eq!(exit as u8, 1);
    assert_eq!(io.error_json()["code"], "BLDV_110");
    assert!(io.output().is_empty());
}

#[tokio::test]
async fn malformed_flags_fail_before_io() {
    let io = Io::standard();
    let exit = run_build_verification_cli_with(
        &args(&["--json", "--unknown"]),
        io.clone(),
        &DefaultCliDependencies,
    )
    .await;
    assert_eq!(exit, Exit::Failed);
    assert_eq!(io.error_json()["code"], "BLDV_107");
}

#[tokio::test]
async fn forwards_network_build_and_container_config() {
    let io = Io::standard();
    let backend = Backend::default();
    let arguments = args(&[
        "--contract-id",
        &id(),
        "--network",
        "testnet",
        "--allow-build-network",
        "--container-name-prefix",
        "demo",
    ]);
    let code = run_build_verification_cli_with(&arguments, io, &backend).await;
    assert_eq!(code, Exit::Verified);
    let opts = backend.records.options.lock().unwrap().take().unwrap();
    assert!(opts.allow_build_network);
    assert_eq!(opts.docker.container_name_prefix.as_deref(), Some("demo"));
    let Some(VerificationNetwork::NetworkConfig(net)) = opts.network else {
        panic!()
    };
    assert_eq!(net.passphrase(), NetworkConfig::testnet().passphrase());
    assert_eq!(
        backend.records.inputs.lock().unwrap()[0],
        Request::strict(VerificationTarget::contract(ContractId(Hash([4; 32]))))
    );
}

#[tokio::test]
async fn invalid_network_prevents_verification() {
    let io = Io::standard();
    let backend = Backend::default();
    let code = run_build_verification_cli_with(
        &args(&["--wasm", "local.wasm", "--rpc-url", "https://other.test"]),
        io.clone(),
        &backend,
    )
    .await;
    assert_eq!(code, Exit::Failed);
    assert!(io.errors().starts_with("ERROR BLDV_117"));
    assert!(backend.records.options.lock().unwrap().is_none());
}

#[tokio::test]
async fn secret_only_reaches_the_provider_options() {
    let io = Io::standard();
    let backend = Backend::default();
    let arguments = args(&[
        "--wasm",
        "local.wasm",
        "--github-owner",
        "org",
        "--github-repository",
        "repo",
        "--github-revision",
        "main",
        "--github-token-env",
        "KEY",
        "--json",
    ]);
    let code = run_build_verification_cli_with(&arguments, io.clone(), &backend).await;
    assert_eq!(code, Exit::Verified);
    let opts = backend.records.options.lock().unwrap().take().unwrap();
    assert_eq!(opts.github_token.unwrap().as_str(), "explicit-test-token");
    assert!(!io.output().contains("explicit-test-token"));
    assert!(!io.errors().contains("explicit-test-token"));
    assert!(
        !json!(backend.records.inputs.lock().unwrap()[0])
            .to_string()
            .contains("explicit-test-token")
    );
}

#[tokio::test]
async fn missing_secret_stops_before_backend_setup() {
    let io = Io::standard();
    let backend = Backend::default();
    let arguments = args(&[
        "--wasm",
        "local.wasm",
        "--github-owner",
        "org",
        "--github-repository",
        "repo",
        "--github-revision",
        "x",
        "--github-token-env",
        "UNKNOWN",
    ]);
    assert_eq!(
        run_build_verification_cli_with(&arguments, io.clone(), &backend).await,
        Exit::Failed
    );
    assert!(io.errors().starts_with("ERROR BLDV_128"));
    assert!(backend.records.options.lock().unwrap().is_none());
}

#[tokio::test]
async fn injected_writer_receives_successful_evidence_and_text_logs() {
    let io = Io::standard();
    let deps = Backend::default();
    let a = args(&[
        "--wasm",
        "local.wasm",
        "--evidence",
        "e.json",
        "--logs",
        "log.txt",
        "--log-format",
        "text",
    ]);
    assert_eq!(
        run_build_verification_cli_with(&a, io, &deps).await,
        Exit::Verified
    );
    assert_eq!(deps.records.documents.lock().unwrap()[0], json!(evidence()));
    let logs = deps.records.logs.lock().unwrap();
    assert_eq!(logs[0], (evidence().logs, Format::Text));
}

#[tokio::test]
async fn explicit_jsonl() {
    let io = Io::standard();
    let deps = Backend::default();
    let a = args(&[
        "--wasm",
        "local.wasm",
        "--logs",
        "out.jsonl",
        "--log-format",
        "jsonl",
    ]);
    assert_eq!(
        run_build_verification_cli_with(&a, io, &deps).await,
        Exit::Verified
    );
    assert_eq!(
        deps.records.logs.lock().unwrap()[0],
        (evidence().logs, Format::Jsonl)
    );
}

#[tokio::test]
async fn package_writers_on_success() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("evidence.json");
    let logs = dir.path().join("events.txt");
    let io = Io::standard();
    let a = args(&[
        "--wasm",
        "local.wasm",
        "--evidence",
        path.to_str().unwrap(),
        "--logs",
        logs.to_str().unwrap(),
        "--log-format",
        "text",
    ]);
    let code = run_build_verification_cli_with(&a, io, &DefaultCliDependencies).await;
    assert_eq!(code as u8, 3);
    assert_eq!(read(&path)["target"]["wasmHash"], sha256_hex(EMPTY));
    assert!(
        fs::read_to_string(logs)
            .unwrap()
            .contains("BLDV_SEP58_METADATA_MISSING")
    );
}

#[tokio::test]
async fn mismatch_prints_an_explanation_and_defaults_to_jsonl() {
    let io = Io::standard();
    let backend = Backend {
        outcome: Ok(mismatch()),
        ..Default::default()
    };
    let code = run_build_verification_cli_with(
        &args(&["--wasm", "local.wasm", "--logs", "a"]),
        io.clone(),
        &backend,
    )
    .await;
    assert_eq!(code as u8, 2);
    assert!(io.output().starts_with("MISMATCH target="));
    assert_eq!(backend.records.logs.lock().unwrap()[0].1, Format::Jsonl);
}

#[tokio::test]
async fn unknown_format_is_a_validation_failure() {
    let io = Io::standard();
    let deps = Backend::default();
    let a = args(&[
        "--wasm",
        "local.wasm",
        "--log-format",
        "csv",
        "--logs",
        "log.csv",
    ]);
    assert_eq!(
        run_build_verification_cli_with(&a, io.clone(), &deps).await,
        Exit::Failed
    );
    assert!(io.errors().starts_with("ERROR BLDV_111"));
    assert!(deps.records.inputs.lock().unwrap().is_empty());
}

#[tokio::test]
async fn log_format_requires_log_destination() {
    let io = Io::standard();
    let a = args(&["--wasm", "local.wasm", "--log-format", "text"]);
    assert_eq!(
        run_build_verification_cli_with(&a, io.clone(), &Backend::default()).await,
        Exit::Failed
    );
    assert!(io.errors().starts_with("ERROR BLDV_112"));
}

#[tokio::test]
async fn log_validation_error_still_writes_a_failure_report() {
    let deps = Backend::default();
    let a = args(&["--log-format", "invalid", "--evidence", "out.json"]);
    let code = run_build_verification_cli_with(&a, Io::standard(), &deps).await;
    assert_eq!(code, Exit::Failed);
    let docs = deps.records.documents.lock().unwrap();
    assert_eq!(docs[0]["status"], "failed");
    assert_eq!(docs[0]["error"]["code"], "BLDV_111");
}

#[tokio::test]
async fn json_result_includes_metadata_and_logs() {
    let io = Io::standard();
    let code = run_build_verification_cli_with(
        &args(&["--wasm", "local.wasm", "--json"]),
        io.clone(),
        &Backend::default(),
    )
    .await;
    assert_eq!(code, Exit::Verified);
    assert_eq!(
        serde_json::from_str::<Value>(&io.output()).unwrap(),
        json!(success())
    );
    assert!(io.errors().is_empty());
}

#[tokio::test]
async fn runs_actual_verifier_against_a_module_with_no_metadata() {
    let io = Io::standard();
    let result = run_build_verification_cli_with(
        &args(&["--wasm", "local.wasm"]),
        io.clone(),
        &DefaultCliDependencies,
    )
    .await;
    assert_eq!(result, Exit::NotApplicable);
    assert_eq!(
        io.output(),
        format!(
            "NOT_APPLICABLE SEP-58 metadata was not found target={}",
            sha256_hex(EMPTY)
        )
    );
}
