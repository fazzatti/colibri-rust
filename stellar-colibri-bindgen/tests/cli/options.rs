use super::*;

#[test]
fn reprompts_before_choosing_network() {
    let mut bad = id();
    bad.pop();
    bad.push('Z');
    let mut io = Wizard::new(&[
        "contract-id",
        "decodeInvocationResult",
        &bad,
        &format!(" {} ", id()),
        "testnet",
    ]);
    let flags = parse_cli_args(&args(&["--output=files", "--out=bindings"])).unwrap();
    let options = resolve_cli_options(&flags, &mut io).unwrap();
    assert_eq!(
        io.questions,
        [
            "source",
            "contract-id",
            "contract-id",
            "contract-id",
            "network"
        ]
    );
    assert_eq!(io.previous[3], bad);
    assert_eq!(io.messages.len(), 2);
    assert_eq!(
        options.source,
        CliSource::Contract {
            network: NetworkConfig::testnet(),
            id: id().parse().unwrap()
        }
    );
}

#[tokio::test]
async fn invalid_contract_before_any_prompt() {
    let mut io = Wizard::new(&[]);
    let err = run_cli(&args(&["--contract-id", "bad"]), &mut io)
        .await
        .unwrap_err();
    assert!(err.is(CBG_001));
    assert!(io.questions.is_empty());
    assert!(io.messages.is_empty());
}

#[test]
fn invalid_hash_before_any_prompt() {
    let mut io = Wizard::new(&[]);
    let flags = parse_cli_args(&args(&["--wasm-hash", "bad"])).unwrap();
    let err = resolve_cli_options(&flags, &mut io).unwrap_err();
    assert!(err.message.contains("64"));
    assert!(io.questions.is_empty());
}

#[test]
fn invalid_url_before_any_prompt() {
    let mut io = Wizard::new(&[]);
    let flags = parse_cli_args(&args(&["--rpc-url", "bad"])).unwrap();
    let err = resolve_cli_options(&flags, &mut io).unwrap_err();
    assert!(err.message.contains("HTTPS"));
    assert!(io.questions.is_empty());
}

#[test]
fn reserved_client_name_before_prompt() {
    let mut io = Wizard::new(&[]);
    let flags = parse_cli_args(&args(&["--client-name", "Option"])).unwrap();
    assert!(
        resolve_cli_options(&flags, &mut io)
            .unwrap_err()
            .is(CBG_001)
    );
    assert!(io.questions.is_empty());
}

#[test]
fn files_deny_package_name_before_prompt() {
    let flags = parse_cli_args(&args(&["--output", "files", "--package-name", "token"])).unwrap();
    let mut io = Wizard::new(&[]);
    assert!(
        resolve_cli_options(&flags, &mut io)
            .unwrap_err()
            .message
            .contains("--output package")
    );
    assert!(io.questions.is_empty());
}

#[test]
fn named_network_denies_passphrase() {
    let flags = parse_cli_args(&args(&[
        "--network",
        "mainnet",
        "--network-passphrase",
        "Testing",
    ]))
    .unwrap();
    let mut io = Wizard::new(&[]);
    assert!(
        resolve_cli_options(&flags, &mut io)
            .unwrap_err()
            .message
            .contains("--network custom")
    );
    assert!(io.questions.is_empty());
}

#[test]
fn computed_network_rejects_passphrase() {
    let flags = parse_cli_args(&args(&[
        "--contract-id",
        &id(),
        "--network-passphrase",
        "Testing",
    ]))
    .unwrap();
    let mut io = Wizard::new(&["testnet"]);
    assert!(
        resolve_cli_options(&flags, &mut io)
            .unwrap_err()
            .message
            .contains("--network custom")
    );
    assert_eq!(io.questions, ["network"]);
}

#[test]
fn answer_files_conflicts_with_package_name() {
    let flags = parse_cli_args(&args(&["--wasm", wasm(), "--package-name", "counter"])).unwrap();
    let mut io = Wizard::new(&["files"]);
    assert!(
        resolve_cli_options(&flags, &mut io)
            .unwrap_err()
            .message
            .contains("--output package")
    );
    assert_eq!(io.questions, ["output"]);
}

#[test]
fn blank_then_cancel() {
    let mut io = Wizard::new(&["", "unknown"]);
    let err = resolve_cli_options(&CliFlags::default(), &mut io).unwrap_err();
    assert!(err.is(CBG_005));
    assert_eq!(io.messages.len(), 2);
    assert_eq!(io.questions, ["source", "source", "source"]);
}

#[test]
fn blank_then_default() {
    let mut io = Wizard::new(&["wasm", wasm(), "", ""]);
    let out = resolve_cli_options(&CliFlags::default(), &mut io).unwrap();
    assert_eq!(out.write.directory, Path::new("./bindings"));
    assert_eq!(out.generate.output, Output::Files);
}

#[test]
fn automation_defaults() {
    let mut io = Wizard::new(&[]);
    let flags = parse_cli_args(&args(&["--wasm", wasm(), "--non-interactive"])).unwrap();
    let out = resolve_cli_options(&flags, &mut io).unwrap();
    assert_eq!(out.write.directory, Path::new("./bindings"));
    assert_eq!(out.generate.client_name, "BindingsDemoContract");
    assert_eq!(out.generate.output, Output::Files);
    assert!(out.generate.include_colibri);
    assert!(!out.include_provenance);
    assert!(!out.write.force);
    assert!(io.questions.is_empty());
    assert!(flags.get("output").is_none());
}

#[test]
fn missing_source_automation() {
    let mut io = Wizard::default();
    assert!(
        resolve_cli_options(&CliFlags::default(), &mut io)
            .unwrap_err()
            .message
            .contains("--source")
    );
    assert!(io.questions.is_empty());
}

#[test]
fn missing_network_automation() {
    let flags = parse_cli_args(&args(&["--contract-id", &id()])).unwrap();
    assert!(
        resolve_cli_options(&flags, &mut Wizard::default())
            .unwrap_err()
            .message
            .contains("--network")
    );
}

#[test]
fn missing_endpoint_automation() {
    let flags = parse_cli_args(&args(&["--contract-id", &id(), "--network", "custom"])).unwrap();
    assert!(
        resolve_cli_options(&flags, &mut Wizard::default())
            .unwrap_err()
            .message
            .contains("--rpc-url")
    );
}

#[test]
fn missing_passphrase_automation() {
    let flags = parse_cli_args(&args(&[
        "--wasm-hash",
        &"01".repeat(32),
        "--network",
        "custom",
        "--rpc-url",
        "https://localhost",
    ]))
    .unwrap();
    assert!(
        resolve_cli_options(&flags, &mut Wizard::default())
            .unwrap_err()
            .message
            .contains("--network-passphrase")
    );
}

#[test]
fn missing_package_in_automation() {
    let flags = parse_cli_args(&args(&["--wasm", wasm(), "--output", "package"])).unwrap();
    assert!(
        resolve_cli_options(&flags, &mut Wizard::default())
            .unwrap_err()
            .message
            .contains("--package-name")
    );
}

#[test]
fn prompts_for_package() {
    let mut io = Wizard::new(&["wasm", wasm(), "package", "demo-token", "./out"]);
    let out = resolve_cli_options(&CliFlags::default(), &mut io).unwrap();
    assert_eq!(out.generate.package_name.as_deref(), Some("demo-token"));
    assert_eq!(out.generate.output, Output::Package);
    assert_eq!(out.write.directory, Path::new("./out"));
    assert_eq!(
        io.questions,
        ["source", "wasm", "output", "package-name", "out"]
    );
    assert!(io.answers.is_empty());
}

#[test]
fn custom_contract_menus() {
    let mut io = Wizard::new(&[
        "contract-id",
        &id(),
        "custom",
        "http://localhost:8000/rpc",
        "My passphrase",
        "files",
        "dest",
    ]);
    let flags = parse_cli_args(&args(&["--allow-http"])).unwrap();
    let out = resolve_cli_options(&flags, &mut io).unwrap();
    assert_eq!(
        io.questions,
        [
            "source",
            "contract-id",
            "network",
            "rpc-url",
            "network-passphrase",
            "output",
            "out"
        ]
    );
    assert_eq!(io.choices, [3, 0, 4, 0, 0, 2, 0]);
    let CliSource::Contract {
        network,
        id: origin,
    } = out.source
    else {
        panic!()
    };
    assert_eq!(network.passphrase(), "My passphrase");
    assert!(network.allow_http());
    assert_eq!(origin.to_string(), id());
    assert_eq!(out.generate.client_name, "ContractClient");
}

#[test]
fn hash_menus() {
    let mut io = Wizard::new(&["wasm-hash", &"ab".repeat(32), "futurenet", "files", "./out"]);
    let out = resolve_cli_options(&CliFlags::default(), &mut io).unwrap();
    assert_eq!(
        io.questions,
        ["source", "wasm-hash", "network", "output", "out"]
    );
    assert_eq!(io.choices, [3, 0, 4, 2, 0]);
    assert_eq!(
        out.source,
        CliSource::Hash {
            network: NetworkConfig::futurenet(),
            hash: Hash([0xab; 32])
        }
    );
}

#[test]
fn mainnet_endpoint_override() {
    let flags = parse_cli_args(&args(&[
        "--contract-id",
        &id(),
        "--network=mainnet",
        "--rpc-url=https://example.org",
    ]))
    .unwrap();
    let out = resolve_cli_options(&flags, &mut Wizard::default()).unwrap();
    let CliSource::Contract { network, .. } = out.source else {
        panic!()
    };
    assert!(network.is_mainnet());
    assert_eq!(network.rpc_url(), Some("https://example.org"));
}

#[test]
fn supplied_names_skip_all_prompts() {
    let mut io = Wizard::new(&[]);
    let f = parse_cli_args(&args(&[
        "--wasm",
        wasm(),
        "--class-name",
        "Counter",
        "--target=cargo",
        "--output=files",
        "--out=out",
        "--force",
        "--include-provenance",
    ]))
    .unwrap();
    let out = resolve_cli_options(&f, &mut io).unwrap();
    assert_eq!(out.generate.client_name, "Counter");
    assert!(out.include_provenance);
    assert!(out.write.force);
    assert!(io.questions.is_empty());
}

#[test]
fn supplied_source_skips_source_menu() {
    let mut io = Wizard::new(&["testnet", "files", "bindings"]);
    let f = parse_cli_args(&args(&["--contract-id", &id()])).unwrap();
    resolve_cli_options(&f, &mut io).unwrap();
    assert_eq!(io.questions, ["network", "output", "out"]);
}

#[test]
fn forced_automation() {
    let mut io = Wizard::new(&[]);
    let f = parse_cli_args(&args(&["--non-interactive"])).unwrap();
    assert!(resolve_cli_options(&f, &mut io).unwrap_err().is(CBG_001));
    assert!(io.questions.is_empty());
}

#[test]
fn unexpected_configuration_failure() {
    struct Broken;
    impl CliIo for Broken {
        fn interactive(&self) -> bool {
            true
        }
        fn ask(&mut self, _: Prompt<'_>) -> stellar_colibri::Result<Option<String>> {
            Err(CBG_004.error("broken terminal"))
        }
        fn log(&mut self, _: &str) {
            panic!()
        }
    }
    let err = resolve_cli_options(&CliFlags::default(), &mut Broken).unwrap_err();
    assert!(err.is(CBG_004));
    assert_eq!(err.message, "broken terminal");
}
#[test]
fn cancel_contract_entry() {
    let mut io = Wizard::new(&["contract-id"]);
    let e = resolve_cli_options(&CliFlags::default(), &mut io).unwrap_err();
    assert!(e.is(CBG_005));
    assert_eq!(io.questions, ["source", "contract-id"]);
}

#[test]
fn cancel_hash_entry() {
    let mut io = Wizard::new(&["wasm-hash"]);
    let e = resolve_cli_options(&CliFlags::default(), &mut io).unwrap_err();
    assert!(e.is(CBG_005));
    assert_eq!(io.questions, ["source", "wasm-hash"]);
}

#[test]
fn cancel_output_selection() {
    let mut io = Wizard::new(&["wasm", wasm()]);
    let e = resolve_cli_options(&CliFlags::default(), &mut io).unwrap_err();
    assert!(e.is(CBG_005));
    assert_eq!(io.questions.last().unwrap(), "output");
}

#[test]
fn cancel_directory_entry() {
    let mut io = Wizard::new(&["wasm", wasm(), "files"]);
    let e = resolve_cli_options(&CliFlags::default(), &mut io).unwrap_err();
    assert!(e.is(CBG_005));
    assert_eq!(io.questions.last().unwrap(), "out");
}

#[test]
fn terminal_output_blocker_is_not_retried() {
    let mut io = Wizard::new(&["wasm", wasm(), "files", wasm(), "other"]);
    let e = resolve_cli_options(&CliFlags::default(), &mut io).unwrap_err();
    assert!(e.is(CBG_004));
    assert_eq!(io.answers.len(), 1);
}

#[tokio::test]
async fn malformed_flag_does_not_prompt() {
    let mut io = Wizard::new(&[]);
    let e = run_cli(&args(&["--typo"]), &mut io).await.unwrap_err();
    assert!(e.is(CBG_001));
    assert!(io.questions.is_empty());
}
