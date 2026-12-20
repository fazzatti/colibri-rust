use super::*;
use ContractBuildVerificationInput as Input;
use VerificationSource as Source;
use VerificationTarget as Target;

#[test]
fn reject_null() {
    assert!(!is_contract_build_verification_input(&Value::Null));
}

#[test]
fn target_required() {
    assert!(Input::from_json(json!({})).unwrap_err().is(BLDV_093));
}

#[test]
fn mode_checked() {
    assert!(!is_contract_build_verification_input(
        &json!({"target":{"wasm":[]},"mode":"other"})
    ));
}

#[test]
fn implicit_strict_mode() {
    let n = Input::from_json(json!({"target":{"wasm":[]}})).unwrap();
    assert_eq!(n.mode(), ContractBuildVerificationMode::StrictSep58);
    assert!(n.source().is_none());
}

#[test]
fn strict_cannot_have_recipe() {
    assert!(!is_contract_build_verification_input(
        &json!({"target":{"wasm":[]},"mode":"strictSep58","recipe":{}})
    ));
}

#[test]
fn out_of_band_requires_source() {
    assert!(!is_contract_build_verification_input(
        &json!({"target":{"wasm":[]},"mode":"outOfBand","recipe":{}})
    ));
}

#[test]
fn out_of_band_rejects_null_recipe() {
    assert!(!is_contract_build_verification_input(
        &json!({"target":{"wasm":[]},"mode":"outOfBand","source":{"type":"path","path":"."},"recipe":null})
    ));
}

#[test]
fn out_of_band_discriminator() {
    let value = json!({"target":{"wasm":[]},"mode":"outOfBand","source":{"type":"path","path":"."},"recipe":{}});
    assert!(is_contract_build_verification_input(&value));
    assert!(Input::from_json(value).unwrap_err().is(BLDV_093));
}

#[test]
fn out_of_band_typed_import() {
    let value = json!({"target":{"wasm":[]},"mode":"outOfBand","source":{"type":"path","path":"."},"recipe":{"image":image()}});
    let parsed = Input::from_json(value.clone()).unwrap();
    assert_eq!(json!(parsed), value);
}

#[test]
fn reject_ambiguous_target() {
    let e = Input::from_json(json!({"target":{"wasm":[],"wasmHash":"a".repeat(64)}})).unwrap_err();
    assert!(e.is(BLDV_093));
}

#[test]
fn wasm_length_replaces_bytes() {
    let request = Input::strict(Target::Wasm {
        wasm: vec![1, 2, 3],
        label: Some("local".into()),
    });
    let value = redact_contract_build_verification_input(&request);
    assert_eq!(
        value,
        json!({"mode":"strictSep58","target":{"kind":"wasm","wasmLength":3,"label":"local"}})
    );
}

#[test]
fn wasm_hash() {
    let r = Input::strict(Target::hash(Hash([0xab; 32])));
    assert_eq!(
        r.redacted()["target"],
        json!({"kind":"wasmHash","wasmHash":"ab".repeat(32)})
    );
}

#[test]
fn contract_id() {
    let id = ContractId(Hash([4; 32]));
    let r = Input::strict(Target::contract(id.clone()));
    assert_eq!(
        r.redacted()["target"],
        json!({"kind":"contractId","contractId":id.to_string()})
    );
}

#[test]
fn external_reference() {
    let external =
        keys::external_reference(&ContractId(Hash([7; 32])).to_string(), b"stable").unwrap();
    let r = Input::strict(Target::external(external));
    assert_eq!(r.redacted()["target"], json!({"kind":"externalRef"}));
}

#[test]
fn archive_without_content() {
    let r = input().with_source(Source::Archive {
        bytes: vec![1, 2],
        name: "source.tar".into(),
        format: Some(VerificationArchiveFormat::Tar),
    });
    assert_eq!(
        r.redacted()["source"],
        json!({"type":"archive","size":2,"name":"source.tar","format":"tar"})
    );
}

#[test]
fn automatic_format() {
    let r = input().with_source(Source::archive("a.zip", [1, 2]));
    assert_eq!(
        r.redacted()["source"],
        json!({"type":"archive","name":"a.zip","size":2})
    );
}

#[test]
fn strips_url_credentials() {
    let r = input().with_source(Source::url(
        "https://alice:secret@example.org/?access_token=secret&abc=1#sig=secret",
    ));
    assert!(!format!("{r:?}").contains("secret"));
    assert_eq!(
        r.redacted()["source"]["url"],
        "https://example.org/?access_token=%3Credacted%3E&abc=1#sig=%3Credacted%3E"
    );
}

#[test]
fn malformed_source_locator() {
    let r = input().with_source(Source::url("secret"));
    assert_eq!(r.redacted()["source"]["url"], "<invalid-url>");
}

#[test]
fn ordinary_paths() {
    let request = input().with_source(Source::path("./source"));
    assert_eq!(
        request.redacted()["source"],
        json!({"type":"path","path":"./source"})
    );
}

#[test]
fn github_location() {
    let src = Source::GithubArchive {
        owner: "stellar".into(),
        repository: "examples".into(),
        revision: "main".into(),
        format: None,
    };
    let v = input().with_source(src.clone()).redacted();
    assert_eq!(v["source"], json!(src));
    assert_eq!(v["source"]["type"], "githubArchive");
}

#[test]
fn structured_recipe() {
    let recipe = oob();
    let r = Input::out_of_band(Target::wasm(WASM), Source::path("."), recipe.clone());
    assert_eq!(r.redacted()["recipe"], json!(recipe));
    assert_eq!(r.redacted()["mode"], "outOfBand");
}

#[test]
fn explicit_recipe_source_credential_redaction() {
    let mut recipe = oob();
    recipe.metadata = Some(vec![Meta::new(
        "source_uri",
        "https://a.test/?apiKey=hidden",
    )]);
    let r = Input::out_of_band(Target::wasm(WASM), Source::path("source"), recipe);
    assert!(!r.redacted().to_string().contains("hidden"));
}

#[test]
fn replace_out_of_band_source() {
    let input = Input::out_of_band(Target::wasm(WASM), Source::path("old"), oob())
        .with_source(Source::path("new"));
    assert_eq!(input.redacted()["source"]["path"], "new");
}

#[test]
fn no_credential_preserves_escape_encoding() {
    let original = "https://example.org/a%20b?q=a%20b#ref";
    assert_eq!(redact_url_credentials(original).unwrap(), original);
}

#[test]
fn recognizes_compact_credential_names() {
    assert!(is_credential_bearing_name("ApiKey"));
}

#[test]
fn recognizes_delimited_credential_names() {
    assert!(is_credential_bearing_name("x-client-token"));
}

#[test]
fn avoids_partial_credential_matches() {
    assert!(!is_credential_bearing_name("monkey"));
}
