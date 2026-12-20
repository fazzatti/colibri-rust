use super::*;

#[test]
fn inline_source() {
    let input = format!("--wasm={}", wasm());
    let f = parse_cli_args(&args(&[&input, "--non-interactive"])).unwrap();
    assert_eq!(f.get("wasm"), Some(wasm()));
    assert!(f.enabled("non-interactive"));
}

#[test]
fn unknown_option() {
    let err = parse_cli_args(&args(&["--typo"])).err().unwrap();
    assert!(err.is(CBG_001));
    assert!(err.message.contains("Unknown"));
}

#[test]
fn missing_terminal_value() {
    assert!(parse_cli_args(&args(&["--wasm"])).is_err());
}

#[test]
fn switch_cannot_be_a_filename() {
    assert!(parse_cli_args(&args(&["--wasm", "--force"])).is_err());
}

#[test]
fn blank_inline_value() {
    assert!(parse_cli_args(&args(&["--wasm="])).is_err());
}

#[test]
fn force_rejects_boolean_argument() {
    assert!(parse_cli_args(&args(&["--force=true"])).is_err());
}

#[test]
fn repeated_force() {
    assert!(parse_cli_args(&args(&["--force", "--force"])).is_err());
}

#[test]
fn no_colibri_rejects_false() {
    assert!(parse_cli_args(&args(&["--no-colibri=false"])).is_err());
}

#[test]
fn duplicate_no_colibri() {
    assert!(parse_cli_args(&args(&["--no-colibri", "--no-colibri"])).is_err());
}

#[test]
fn duplicated_output() {
    assert!(parse_cli_args(&args(&["--out=a", "--out", "b"])).is_err());
}

#[test]
fn duplicate_client_alias() {
    assert!(parse_cli_args(&args(&["--client-name", "Example", "--class-name=Second"])).is_err());
}

#[test]
fn positional_not_supported() {
    assert!(parse_cli_args(&args(&["foo"])).is_err());
}

#[test]
fn mutually_exclusive_sources() {
    let e = parse_cli_args(&args(&["--wasm", "x", "--contract-id", "y"]))
        .err()
        .unwrap();
    assert!(e.message.contains("only one"));
}

#[test]
fn remote_sources_exclusive() {
    assert!(parse_cli_args(&args(&["--wasm-hash", "x", "--contract-id", "y"])).is_err());
}

#[test]
fn inline_preserves_equals() {
    let f = parse_cli_args(&args(&["--rpc-url=https://example.org/?a=b"])).unwrap();
    assert_eq!(f.get("rpc-url"), Some("https://example.org/?a=b"));
}
