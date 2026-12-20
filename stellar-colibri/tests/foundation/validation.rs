use serde_json::json;
use stellar_colibri::validation::*;

#[test]
fn null_has_no_defined_value() {
    assert!(!is_defined(&Value::Null));
}

#[test]
fn false_is_defined() {
    assert!(is_defined(&json!(false)));
}

#[test]
fn zero_is_a_valid_muxed_id() {
    assert!(is_muxed_id("0"));
}

#[test]
fn a_twenty_digit_muxed_id_has_the_expected_shape() {
    assert!(is_muxed_id("18446744073709551615"));
}

#[test]
fn the_shape_check_leaves_overflow_to_the_native_account_parser() {
    assert!(is_muxed_id("18446744073709551616"));
}

#[test]
fn an_empty_muxed_id_cannot_select_zero() {
    assert!(!is_muxed_id(""));
}

#[test]
fn left_padded_muxed_id_rejected() {
    assert!(!is_muxed_id("01"));
}

#[test]
fn muxed_ids_are_unsigned_decimal() {
    assert!(!is_muxed_id("-32"));
}

#[test]
fn a_twenty_one_digit_muxed_id_is_rejected() {
    assert!(!is_muxed_id("100000000000000000000"));
}

#[test]
fn a_zero_weight_can_disable_a_signer() {
    assert!(is_signing_threshold(&json!(0)));
}

#[test]
fn highest_signer_weight() {
    assert!(is_signing_threshold(&json!(255.0)));
}

#[test]
fn a_fractional_weight_is_rejected() {
    assert!(!is_signing_threshold(&json!(1.5)));
}

#[test]
fn negative_weights_are_rejected() {
    assert!(!is_signing_threshold(&json!(-1)));
}

#[test]
fn threshold_overflow_is_rejected() {
    assert!(!is_signing_threshold(&json!(256)));
}

#[test]
fn a_decimal_string_is_not_a_signing_weight() {
    assert!(!is_signing_threshold(&json!("1")));
}

#[test]
fn named_network_shape() {
    assert!(is_network_config(
        &json!({"type":"testnet","networkPassphrase":"Test SDF Network ; September 2015"})
    ));
}

#[test]
fn rejects_an_unknown_network_type() {
    assert!(!is_network_config(
        &json!({"type":"local","networkPassphrase":"custom"})
    ));
}

#[test]
fn a_passphrase_alone_does_not_identify_a_config() {
    assert!(!is_network_config(&json!({"networkPassphrase":"local"})));
}

#[test]
fn type_without_passphrase_is_incomplete() {
    assert!(!is_network_config(&json!({"type":"testnet"})));
}

#[test]
fn null_is_not_a_network() {
    assert!(!is_network_config(&Value::Null));
}

#[test]
fn lower_case_sha256() {
    assert!(is_wasm_hash(&"12ab".repeat(16)));
}

#[test]
fn rejects_upper_case_wasm_digest() {
    assert!(!is_wasm_hash(&"CA".repeat(32)));
}

#[test]
fn rejects_short_wasm_digest() {
    assert!(!is_wasm_hash("abcd"));
}

#[test]
fn rejects_non_hexadecimal_wasm_digest() {
    assert!(!is_wasm_hash(&"w".repeat(64)));
}

#[test]
fn mixed_letter_and_digit_code() {
    assert!(is_alphanumeric("Example2x"));
}

#[test]
fn code_must_be_ascii() {
    assert!(!is_alphanumeric("café"));
}

#[test]
fn code_must_not_be_empty() {
    assert!(!is_alphanumeric(""));
}

#[test]
fn domain_can_include_multiple_labels() {
    assert!(is_domain("one.two-3.Example.COM"));
}

#[test]
fn domain_must_not_contain_a_scheme() {
    assert!(!is_domain("https://example.org"));
}

#[test]
fn domain_must_have_a_suffix() {
    assert!(!is_domain("localhost"));
}

#[test]
fn domain_cannot_start_with_a_dot() {
    assert!(!is_domain(".org"));
}

#[test]
fn domain_cannot_contain_two_consecutive_dots() {
    assert!(!is_domain("a..org"));
}

#[test]
fn domain_suffix_is_alphabetic() {
    assert!(!is_domain("name.t3st"));
}

#[test]
fn domain_suffix_is_at_least_two_characters() {
    assert!(!is_domain("name.a"));
}
