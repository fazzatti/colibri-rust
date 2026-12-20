use super::*;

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
