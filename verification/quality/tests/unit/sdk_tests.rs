use super::*;

#[test]
fn coverage_collects_only_current_test_and_cli_objects() {
    let artifacts = coverage::artifacts(br#"{"reason":"compiler-artifact","manifest_path":"stellar-colibri/Cargo.toml","target":{"kind":["test"],"name":"contracts"},"executable":"tests/contracts"}
{"reason":"compiler-artifact","manifest_path":"stellar-colibri-testkit/Cargo.toml","target":{"kind":["example"],"name":"test-network"},"executable":"examples/test-network"}
{"reason":"compiler-artifact","target":{"kind":["bin"]},"executable":"bin/verifier"}
{"reason":"compiler-artifact","target":{"kind":["lib"]},"executable":null}
{"reason":"build-finished","success":true}"#).unwrap();
    assert_eq!(artifacts.objects.len(), 2);
    assert!(
        artifacts
            .objects
            .contains(std::path::Path::new("tests/contracts"))
    );
    assert!(
        artifacts
            .objects
            .contains(std::path::Path::new("bin/verifier"))
    );
    assert_eq!(
        artifacts.program(KIT, "example", "test-network").unwrap(),
        std::path::Path::new("examples/test-network")
    );
}

#[test]
fn coverage_selects_the_workspace_quickstart_target_for_each_crate() {
    let build = coverage::artifacts(br#"{"reason":"compiler-artifact","manifest_path":"stellar-colibri/Cargo.toml","target":{"kind":["test"],"name":"quickstart"},"executable":"tests/sdk"}
{"reason":"compiler-artifact","manifest_path":"stellar-colibri-testkit/Cargo.toml","target":{"kind":["test"],"name":"quickstart"},"executable":"tests/lifecycle"}
{"reason":"compiler-artifact","manifest_path":"stellar-colibri-verify/Cargo.toml","target":{"kind":["test"],"name":"quickstart"},"executable":"tests/builds"}"#).unwrap();
    assert_eq!(
        build.program(SDK, "test", "quickstart").unwrap(),
        std::path::Path::new("tests/sdk")
    );
    assert_eq!(
        build.program(KIT, "test", "quickstart").unwrap(),
        std::path::Path::new("tests/lifecycle")
    );
    assert_eq!(
        build.program(VERIFY, "test", "quickstart").unwrap(),
        std::path::Path::new("tests/builds")
    );
}

#[test]
fn missing_integration_target_cannot_fall_back_to_another_package() {
    let build = coverage::artifacts(br#"{"reason":"compiler-artifact","manifest_path":"stellar-colibri/Cargo.toml","target":{"kind":["test"],"name":"quickstart"},"executable":"tests/sdk"}"#).unwrap();
    assert!(build.program(VERIFY, "test", "quickstart").is_err());
}

#[test]
fn conflicting_binaries_for_the_same_target_are_rejected() {
    assert!(coverage::artifacts(br#"{"reason":"compiler-artifact","manifest_path":"stellar-colibri/Cargo.toml","target":{"kind":["test"],"name":"quickstart"},"executable":"tests/sdk"}
{"reason":"compiler-artifact","manifest_path":"stellar-colibri/Cargo.toml","target":{"kind":["test"],"name":"quickstart"},"executable":"tests/other"}"#).is_err());
}

#[test]
fn coverage_rejects_an_empty_build_instead_of_scanning_old_binaries() {
    assert!(coverage::artifacts(br#"{"reason":"build-finished","success":true}"#).is_err());
}

fn llvm_sample() -> serde_json::Value {
    serde_json::json!({"data":[{
        "files":[
            {"filename":"src/z.rs","summary":{
                "branches":{"covered":0,"count":0},
                "functions":{"covered":1,"count":1},
                "lines":{"covered":1,"count":1}
            }},
            {"filename":"src/a.rs","summary":{
                "branches":{"covered":1,"count":2},
                "functions":{"covered":1,"count":3},
                "lines":{"covered":2,"count":9}
            }}
        ],
        "totals":{
            "branches":{"covered":1,"count":2},
            "functions":{"covered":2,"count":4},
            "lines":{"covered":3,"count":10}
        }
    }]})
}

#[test]
fn terminal_coverage_lists_sorted_files_and_weighted_totals() {
    let table = table::render(&llvm_sample(), std::path::Path::new("."), false).unwrap();
    assert_eq!(
        table,
        concat!(
            "| File      | Branch % | Function % | Line % |\n",
            "| --------- | -------- | ---------- | ------ |\n",
            "| src/a.rs  |     50.0 |       33.3 |   22.2 |\n",
            "| src/z.rs  |        — |      100.0 |  100.0 |\n",
            "| All files |     50.0 |       50.0 |   30.0 |\n"
        )
    );
}

#[test]
fn stable_coverage_labels_regions_instead_of_claiming_branch_data() {
    let mut data = llvm_sample();
    let report = &mut data["data"][0];
    report["totals"]["branches"] = serde_json::json!({"count":0,"covered":0});
    report["totals"]["regions"] = serde_json::json!({"count":7,"covered":4});
    report["files"][0]["summary"]["regions"] = serde_json::json!({"count":2,"covered":2});
    report["files"][1]["summary"]["regions"] = serde_json::json!({"count":5,"covered":2});
    let table = table::render(&data, std::path::Path::new("."), false).unwrap();
    assert!(table.starts_with("| File      | Region % |"));
    assert!(table.contains("| All files |     57.1 |"));
}

#[test]
fn near_complete_line_coverage_never_rounds_to_full_coverage() {
    let mut data = llvm_sample();
    data["data"][0]["totals"]["lines"] = serde_json::json!({"covered":26033,"count":26034});
    let table = table::render(&data, std::path::Path::new("."), false).unwrap();
    assert!(table.ends_with("|   <100 |\n"));
}

#[test]
fn absent_llvm_counts_are_an_error() {
    assert!(
        table::render(
            &serde_json::json!({"data":[]}),
            std::path::Path::new("."),
            false
        )
        .is_err()
    );
}

#[test]
fn empty_source_selection_cannot_report_full_coverage() {
    let mut data = llvm_sample();
    data["data"][0]["totals"]["lines"] = serde_json::json!({"covered":0,"count":0});
    assert!(table::render(&data, std::path::Path::new("."), false).is_err());
}

#[test]
fn coverage_rejects_more_hits_than_instrumented_lines() {
    let mut data = llvm_sample();
    data["data"][0]["totals"]["lines"] = serde_json::json!({"covered":2,"count":1});
    assert!(table::render(&data, std::path::Path::new("."), false).is_err());
}

#[test]
fn partial_lines_are_visible_before_the_build_finishes() {
    let mut output = Vec::new();
    let mut totals = Totals::default();
    totals
        .stream(&b"test builds::offline ... "[..], &mut output)
        .unwrap();
    assert_eq!(output, b"test builds::offline ... ");
    assert_eq!(totals, Totals::default());
}

#[test]
fn split_verdicts_are_counted_once_and_preserve_original_output() {
    let first = &b"progress\r\ntest res"[..];
    let last = &b"ult: ok. 9 passed; 0 failed; 0 ignored\r\n"[..];
    let mut output = Vec::new();
    let mut totals = Totals::default();
    totals.stream(first.chain(last), &mut output).unwrap();
    assert_eq!(output, [first, last].concat());
    assert_eq!(totals.passed, 9);
}

#[test]
fn totals_include_doctests_and_native_targets() {
    let mut totals = Totals::default();
    totals.collect("test result: ok. 12 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out; finished in 1.00s");
    totals.collect("test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s");
    assert_eq!(totals.passed, 16);
    assert_eq!(totals.ignored, 3);
    assert_eq!(totals.failed, 0);
}

#[test]
fn failed_tests_are_visible_in_totals() {
    let mut totals = Totals::default();
    totals
        .collect("test result: FAILED. 1 passed; 2 failed; 3 ignored; 0 measured; 1 filtered out");
    assert_eq!(totals.failed, 2);
}

#[test]
fn test_output_is_not_a_verdict() {
    let mut totals = Totals::default();
    totals.collect("test my_test ... ok");
    assert_eq!(totals, Totals::default());
}

#[test]
fn empty_file_argument_is_rejected() {
    assert!(Selection::from_path("", "").is_err());
}

#[test]
fn ordinary_test_module_keeps_its_suite_and_name_filter() {
    let selection = Selection::parse(
        "stellar-colibri/tests/contracts/calls.rs".as_ref(),
        "invocation_value_and_receipt",
    )
    .unwrap();
    assert_eq!(selection.package, SDK);
    assert_eq!(selection.target, "contracts");
    assert_eq!(selection.filter, "calls::invocation_value_and_receipt");
}

#[test]
fn an_entire_quickstart_target_selects_the_network_runner() {
    let selection =
        Selection::parse("stellar-colibri/tests/quickstart/main.rs".as_ref(), "").unwrap();
    assert_eq!(selection.target, "quickstart");
    assert!(selection.filter.is_empty());
}

#[test]
fn verifier_quickstart_selects_the_verifier_not_the_runtime() {
    let selection = Selection::parse(
        "stellar-colibri-verify/tests/quickstart/main.rs".as_ref(),
        "",
    )
    .unwrap();
    assert_eq!(selection.package, VERIFY);
    assert_eq!(selection.target, "quickstart");
}

#[test]
fn private_library_test_uses_its_compiled_module_name() {
    let selection = Selection::parse("stellar-colibri/tests/unit/memoize.rs".as_ref(), "").unwrap();
    assert_eq!(selection.target, "lib");
    assert_eq!(selection.filter, "memoize::tests::");
}

#[test]
fn file_cannot_enable_public_deployment() {
    assert!(Selection::parse("stellar-colibri-verify/tests/testnet/main.rs".as_ref(), "").is_err());
}

#[test]
fn flags_cannot_be_injected_as_filters() {
    assert!(
        Selection::parse(
            "stellar-colibri/tests/quickstart/main.rs".as_ref(),
            "--hold"
        )
        .is_err()
    );
}

#[test]
fn environment_modules_select_their_actual_test_paths() {
    for (file, target, prefix) in [
        ("unit/mod", "lib", "env::tests::"),
        ("unit/queue", "lib", "env::tests::queue::"),
        ("unit/profiles", "lib", "env::tests::profiles::"),
        ("unit/core_v30", "lib", "env::tests::core_v30::"),
        ("unit/enforcing", "lib", "env::soroban::invoke::vm::tests::"),
        ("unit/snapshot", "lib", "env::snapshot::tests::"),
        ("environment", "environment", ""),
    ] {
        let path = format!("stellar-colibri-testkit/tests/{file}.rs");
        let selected = Selection::parse(path.as_ref(), "case").unwrap();
        assert_eq!(selected.package, "stellar-colibri-testkit");
        assert_eq!(selected.target, target);
        assert_eq!(selected.filter, format!("{prefix}case"));
    }
}
