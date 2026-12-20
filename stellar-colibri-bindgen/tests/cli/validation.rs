use super::*;

#[test]
fn checksum_validated() {
    assert!(validate_cli_value("contract-id", &id(), false).is_ok());
}

#[test]
fn checksum_rejected() {
    let mut wrong = id();
    wrong.replace_range(8..12, "FFFF");
    assert!(
        validate_cli_value("contract-id", &wrong, false)
            .unwrap_err()
            .is(CBG_001)
    );
}

#[test]
fn account_rejected() {
    assert!(
        validate_cli_value(
            "contract-id",
            "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
            false
        )
        .is_err()
    );
}

#[test]
fn uppercase_hash() {
    assert!(validate_cli_value("wasm-hash", &"CD".repeat(32), false).is_ok());
}

#[test]
fn hash_not_hex() {
    assert!(validate_cli_value("wasm-hash", &"zz".repeat(32), false).is_err());
}

#[test]
fn truncated_hash() {
    assert!(validate_cli_value("wasm-hash", &"1".repeat(63), false).is_err());
}

#[test]
fn invalid_network() {
    assert!(validate_cli_value("network", "local", false).is_err());
}

#[test]
fn invalid_target() {
    assert!(validate_cli_value("target", "npm", false).is_err());
}

#[test]
fn invalid_output() {
    assert!(validate_cli_value("output", "registry", false).is_err());
}

#[test]
fn blank_value() {
    assert!(validate_cli_value("network-passphrase", "  ", false).is_err());
}

#[test]
fn absolute_https() {
    assert!(validate_cli_value("rpc-url", "https://example.test:443/rpc", false).is_ok());
}

#[test]
fn opt_in_http() {
    assert!(validate_cli_value("rpc-url", "http://localhost:8000/rpc", true).is_ok());
}

#[test]
fn http_disabled_by_default() {
    let err = validate_cli_value("rpc-url", "http://localhost:8000/rpc", false).unwrap_err();
    assert!(err.message.contains("--allow-http"));
}

#[test]
fn malformed_absolute_url() {
    assert!(validate_cli_value("rpc-url", "https://", true).is_err());
}

#[test]
fn unsupported_protocol() {
    assert!(validate_cli_value("rpc-url", "ftp://bad", true).is_err());
}

#[test]
fn schemeless() {
    assert!(validate_cli_value("rpc-url", "rpc.example.org", true).is_err());
}

#[test]
fn shared_client_rules() {
    let flag = validate_cli_value("client-name", "not a name", false).unwrap_err();
    assert_eq!(
        flag.message,
        validate_client_name("not a name").unwrap_err().message
    );
}

#[test]
fn shared_package_rules() {
    let flag = validate_cli_value("package-name", "@me/token", false).unwrap_err();
    assert_eq!(
        flag.message,
        validate_package_name("@me/token").unwrap_err().message
    );
}

#[test]
fn readable_input() {
    validate_cli_value("wasm", wasm(), false).unwrap();
}

#[test]
fn missing_input() {
    let err = validate_cli_value("wasm", "missing.wasm", false).unwrap_err();
    assert!(err.message.contains("Cannot read"));
}

#[test]
fn directory_not_an_input() {
    assert!(
        validate_cli_value("wasm", ".", false)
            .unwrap_err()
            .message
            .contains("regular")
    );
}

#[test]
fn create_no_directories() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("one/two/three");
    validate_cli_value("out", path.to_str().unwrap(), false).unwrap();
    assert!(!path.exists());
}

#[test]
fn output_cannot_be_a_file() {
    assert!(validate_cli_value("out", wasm(), false).is_err());
}

#[test]
fn file_as_parent() {
    assert!(validate_cli_value("out", &format!("{}/child", wasm()), false).is_err());
}

#[test]
fn null_path() {
    let err = validate_cli_value("wasm", "./bad\0", false).unwrap_err();
    assert!(err.message.contains("null"));
}

#[test]
fn null_destination() {
    assert!(validate_cli_value("out", "./bad\0", false).is_err());
}
