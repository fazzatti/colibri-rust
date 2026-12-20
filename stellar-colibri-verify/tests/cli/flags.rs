use super::*;

#[test]
fn typed_flags() {
    let f = parse_build_verification_flags(&args(&[
        "--json",
        "--wasm",
        "local.wasm",
        "--quiet",
        "--allow-http",
        "--allow-build-network",
    ]))
    .unwrap();
    assert!(f.has("json"));
    assert!(f.has("quiet"));
    assert!(f.has("allow-http"));
    assert!(f.has("allow-build-network"));
    assert_eq!(
        get_build_verification_string_flag(&f, "wasm"),
        Some("local.wasm")
    );
    assert_eq!(get_build_verification_string_flag(&f, "json"), None);
    assert_eq!(get_build_verification_string_flag(&f, "other"), None);
}

#[test]
fn single_hyphen_is_a_valid_value() {
    assert_eq!(
        parse_build_verification_flags(&args(&["--source", "-archive"]))
            .unwrap()
            .value("source"),
        Some("-archive")
    );
}

#[test]
fn short_help() {
    assert!(
        parse_build_verification_flags(&args(&["-h"]))
            .unwrap()
            .help()
            .unwrap()
    );
}

#[test]
fn positional_argument() {
    assert!(
        parse_build_verification_flags(&args(&["file"]))
            .unwrap_err()
            .is(BLDV_106)
    );
}

#[test]
fn unknown_short_flag() {
    assert!(
        parse_build_verification_flags(&args(&["-X"]))
            .unwrap_err()
            .is(BLDV_107)
    );
}

#[test]
fn unknown_long_flag() {
    assert!(
        parse_build_verification_flags(&args(&["--github-token"]))
            .unwrap_err()
            .is(BLDV_107)
    );
}

#[test]
fn duplicate_help() {
    assert!(
        parse_build_verification_flags(&args(&["--help", "-h"]))
            .unwrap_err()
            .is(BLDV_108)
    );
}

#[test]
fn duplicate_value() {
    assert!(
        parse_build_verification_flags(&args(&["--source", "a", "--source", "b"]))
            .unwrap_err()
            .is(BLDV_108)
    );
}

#[test]
fn duplicate_boolean() {
    assert!(
        parse_build_verification_flags(&args(&["--quiet", "--quiet"]))
            .unwrap_err()
            .is(BLDV_108)
    );
}

#[test]
fn missing_last_value() {
    assert!(
        parse_build_verification_flags(&args(&["--wasm"]))
            .unwrap_err()
            .is(BLDV_109)
    );
}

#[test]
fn empty_value() {
    assert!(
        parse_build_verification_flags(&args(&["--wasm", ""]))
            .unwrap_err()
            .is(BLDV_109)
    );
}

#[test]
fn short_help_is_not_a_value() {
    assert!(
        parse_build_verification_flags(&args(&["--wasm", "-h"]))
            .unwrap_err()
            .is(BLDV_109)
    );
}

#[test]
fn long_flag_is_not_a_value() {
    assert!(
        parse_build_verification_flags(&args(&["--wasm", "--quiet"]))
            .unwrap_err()
            .is(BLDV_109)
    );
}

#[tokio::test]
async fn address_target() {
    let t = verification_target_from_flags(&flags(&["--contract-id", &id()]), &Terminal)
        .await
        .unwrap();
    assert_eq!(t, VerificationTarget::contract(ContractId(Hash([4; 32]))));
}

#[tokio::test]
async fn invalid_address_rejected_before_ledger_lookup() {
    let e = verification_target_from_flags(&flags(&["--contract-id", "C-invalid"]), &Terminal)
        .await
        .unwrap_err();
    assert!(e.is(BLDV_113));
}

#[tokio::test]
async fn wasm_hash_target() {
    let t = verification_target_from_flags(&flags(&["--wasm-hash", HASH]), &Terminal)
        .await
        .unwrap();
    assert_eq!(
        t,
        VerificationTarget::hash(Hash(hex::decode(HASH).unwrap().try_into().unwrap()))
    );
}

#[tokio::test]
async fn wrong_hash_width() {
    let e = verification_target_from_flags(&flags(&["--wasm-hash", "deadbeef"]), &Terminal)
        .await
        .unwrap_err();
    assert!(e.is(BLDV_113));
}

#[tokio::test]
async fn local_wasm_target() {
    let t = verification_target_from_flags(&flags(&["--wasm", "local.wasm"]), &Io::default())
        .await
        .unwrap();
    assert_eq!(
        t,
        VerificationTarget::Wasm {
            wasm: EMPTY.to_vec(),
            label: Some("local.wasm".into())
        }
    );
}

#[tokio::test]
async fn malformed_binary_reference_tag() {
    let f = flags(&[
        "--external-ref-owner",
        &id(),
        "--external-ref-tag-base64",
        "!!!",
    ]);
    assert!(
        verification_target_from_flags(&f, &Terminal)
            .await
            .unwrap_err()
            .is(BLDV_135)
    );
}

#[tokio::test]
async fn retains_binary_reference_tag() {
    let f = flags(&[
        "--external-ref-owner",
        &id(),
        "--external-ref-tag-base64",
        "/wA=",
    ]);
    let VerificationTarget::ExternalRef { external_ref, .. } =
        verification_target_from_flags(&f, &Terminal).await.unwrap()
    else {
        panic!()
    };
    assert_eq!(external_ref.tag.0.as_slice(), [255, 0]);
    assert_eq!(external_ref.executable_owner.to_string(), id());
}

#[tokio::test]
async fn encodes_text_reference_tag() {
    let f = flags(&["--external-ref-tag", "été", "--external-ref-owner", &id()]);
    let VerificationTarget::ExternalRef { external_ref, .. } =
        verification_target_from_flags(&f, &Terminal).await.unwrap()
    else {
        panic!()
    };
    assert_eq!(external_ref.tag.0.as_slice(), "été".as_bytes());
}

#[tokio::test]
async fn two_tags_are_ambiguous() {
    let f = flags(&[
        "--external-ref-owner",
        &id(),
        "--external-ref-tag-base64",
        "AA==",
        "--external-ref-tag",
        "z",
    ]);
    assert!(
        verification_target_from_flags(&f, &Terminal)
            .await
            .unwrap_err()
            .is(BLDV_134)
    );
}

#[tokio::test]
async fn invalid_owner() {
    let f = flags(&["--external-ref-owner", "invalid", "--external-ref-tag", "a"]);
    assert!(
        verification_target_from_flags(&f, &Terminal)
            .await
            .unwrap_err()
            .is(BLDV_134)
    );
}

#[tokio::test]
async fn owner_without_tag() {
    let f = flags(&["--external-ref-owner", &id()]);
    assert!(
        verification_target_from_flags(&f, &Terminal)
            .await
            .unwrap_err()
            .is(BLDV_134)
    );
}

#[tokio::test]
async fn tag_without_owner() {
    let f = flags(&["--external-ref-tag-base64", "AA=="]);
    assert!(
        verification_target_from_flags(&f, &Terminal)
            .await
            .unwrap_err()
            .is(BLDV_134)
    );
}

#[tokio::test]
async fn no_target() {
    assert!(
        verification_target_from_flags(&flags(&[]), &Terminal)
            .await
            .unwrap_err()
            .is(BLDV_113)
    );
}

#[tokio::test]
async fn ambiguous_targets() {
    let f = flags(&["--contract-id", &id(), "--wasm", "local.wasm"]);
    assert!(
        verification_target_from_flags(&f, &Terminal)
            .await
            .unwrap_err()
            .is(BLDV_113)
    );
}

#[tokio::test]
async fn missing_file() {
    let f = flags(&["--wasm", "absent.wasm"]);
    let e = verification_target_from_flags(&f, &Io::default())
        .await
        .unwrap_err();
    assert!(e.is(BLDV_114));
    assert!(e.message.contains("absent.wasm"));
}
