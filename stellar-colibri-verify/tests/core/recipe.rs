use super::*;

#[test]
fn no_recipe() {
    let data = extract_contract_metadata(HELLO).unwrap();
    assert!(parse_sep58_recipe(&data).unwrap().is_none());
}

#[test]
fn defaults_to_stellar_contract_build() {
    let r = parse_sep58_recipe(&recipe()).unwrap().unwrap();
    assert_eq!(r.arguments, command());
    assert_eq!(r.image, image());
    assert_eq!(r.source_uri, None);
    assert_eq!(r.source_sha256, Some("0".repeat(64)));
}

#[test]
fn metadata_excludes_only_regenerated_fields() {
    let mut entries = recipe();
    entries.extend([
        Meta::new("cliver", "26"),
        Meta::new("rsver", "1"),
        Meta::new("rssdkver", "25"),
        Meta::new("custom", "hello 🐦"),
    ]);
    let parsed = parse_sep58_recipe(&entries).unwrap().unwrap();
    let mut expected = recipe();
    expected.push(Meta::new("custom", "hello 🐦"));
    assert_eq!(parsed.metadata, expected);
}

#[test]
fn matches_deno_strict_recipe_bytes() {
    let metadata = extract_contract_metadata(WASM).unwrap();
    let r = parse_sep58_recipe(&metadata).unwrap().unwrap();
    assert_eq!(json!(r), reference()["upgradeable-v1"]["recipe"]);
}

#[test]
fn matches_deno_for_the_second_artifact() {
    let metadata = extract_contract_metadata(V2).unwrap();
    let r = parse_sep58_recipe(&metadata).unwrap().unwrap();
    assert_eq!(json!(r), reference()["upgradeable-v2"]["recipe"]);
}

#[test]
fn requires_image() {
    let e = parse_sep58_recipe(&recipe()[1..]).unwrap_err();
    assert!(e.is(BLDV_006));
    assert_eq!(e.data().unwrap()["key"], "bldimg");
}

#[test]
fn requires_source_digest() {
    let e = parse_sep58_recipe(&recipe()[..1]).unwrap_err();
    assert!(e.is(BLDV_006));
    assert_eq!(e.data().unwrap()["key"], "source_sha256");
}

#[test]
fn unqualified_image() {
    let mut entries = recipe();
    entries[0].value = format!("example/token@sha256:{}", "a".repeat(64));
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_006));
}

#[test]
fn duplicate_image() {
    let mut entries = recipe();
    entries.push(entries[0].clone());
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_005));
}

#[test]
fn duplicate_source_uri() {
    let mut entries = recipe();
    entries.extend([
        Meta::new("source_uri", "https://a"),
        Meta::new("source_uri", "https://b"),
    ]);
    let e = parse_sep58_recipe(&entries).unwrap_err();
    assert!(e.is(BLDV_005));
    assert_eq!(e.data().unwrap()["key"], "source_uri");
}

#[test]
fn duplicate_source_checksum() {
    let mut entries = recipe();
    entries.push(entries[1].clone());
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_005));
}

#[test]
fn empty_argument_among_valid_arguments() {
    let mut entries = recipe();
    entries.extend([Meta::new("bldarg", "contract"), Meta::new("bldarg", "")]);
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_006));
}

#[test]
fn malformed_option_after_valid_flags() {
    let mut entries = recipe();
    entries.extend([Meta::new("bldopt", "--locked"), Meta::new("bldopt", "-v")]);
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_006));
}

#[test]
fn out_of_band_defaults() {
    let normalized = parse_out_of_band_recipe(&oob()).unwrap();
    assert_eq!(normalized.arguments, command());
    assert!(normalized.options.is_empty());
    assert!(normalized.metadata.is_empty());
    assert!(normalized.source_uri.is_none());
    assert!(normalized.source_sha256.is_none());
}

#[test]
fn out_of_band_no_digest() {
    let mut recipe = oob();
    recipe.image = "docker.io/stellar/stellar-cli:latest".into();
    assert!(parse_out_of_band_recipe(&recipe).unwrap_err().is(BLDV_006));
}

#[test]
fn out_of_band_empty_command() {
    let mut recipe = oob();
    recipe.arguments = Some(vec![]);
    assert!(parse_out_of_band_recipe(&recipe).unwrap_err().is(BLDV_006));
}

#[test]
fn out_of_band_empty_argument() {
    let mut recipe = oob();
    recipe.arguments = Some(args(&["contract", ""]));
    assert!(parse_out_of_band_recipe(&recipe).unwrap_err().is(BLDV_006));
}

#[test]
fn out_of_band_short_option() {
    let mut recipe = oob();
    recipe.options = Some(args(&["-v"]));
    assert!(parse_out_of_band_recipe(&recipe).unwrap_err().is(BLDV_006));
}

#[test]
fn out_of_band_bad_source_hash() {
    let mut recipe = oob();
    recipe.source_sha256 = Some("FE".repeat(32));
    assert!(parse_out_of_band_recipe(&recipe).unwrap_err().is(BLDV_006));
}

#[test]
fn explicit_out_of_band() {
    let mut recipe = oob();
    recipe.arguments = Some(command());
    recipe.source_sha256 = Some("f".repeat(64));
    recipe.options = Some(args(&["--release"]));
    let r = parse_out_of_band_recipe(&recipe).unwrap();
    assert_eq!(r.source_sha256, recipe.source_sha256);
    assert_eq!(r.options, ["--release"]);
}

#[test]
fn command_replays_metadata_last() {
    let mut data = oob();
    data.options = Some(args(&["--locked", "--package=hello"]));
    data.metadata = Some(vec![
        Meta::new("name", "hello world"),
        Meta::new("field", "$shell=a"),
    ]);
    let r = parse_out_of_band_recipe(&data).unwrap();
    assert_eq!(
        create_contract_build_arguments(&r),
        [
            "contract",
            "build",
            "--locked",
            "--package=hello",
            "--meta",
            "name=hello world",
            "--meta",
            "field=$shell=a"
        ]
    );
}

#[test]
fn v1_argv_matches_deno() {
    let recipe = parse_sep58_recipe(&extract_contract_metadata(WASM).unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(
        json!(create_contract_build_arguments(&recipe)),
        reference()["upgradeable-v1"]["argv"]
    );
}

#[test]
fn v2_argv_matches_deno() {
    let recipe = parse_sep58_recipe(&extract_contract_metadata(V2).unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(
        json!(create_contract_build_arguments(&recipe)),
        reference()["upgradeable-v2"]["argv"]
    );
}

#[test]
fn trailing_flag_newline() {
    let mut entries = recipe();
    entries.push(Meta::new("bldopt", "--locked\n"));
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_006));
}

#[test]
fn trailing_value_newline() {
    let mut entries = recipe();
    entries.push(Meta::new("bldopt", "--features=a\n"));
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_006));
}

#[test]
fn trailing_argument_newline() {
    let mut entries = recipe();
    entries.push(Meta::new("bldarg", "command\n"));
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_006));
}

#[test]
fn embedded_argument_newline() {
    let mut entries = recipe();
    entries.push(Meta::new("bldarg", "contract\nbuild"));
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_006));
}

#[test]
fn source_with_whitespace() {
    let mut entries = recipe();
    entries.push(Meta::new("source_uri", "https://example.org/a b"));
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_006));
}

#[test]
fn source_with_missing_scheme() {
    let mut entries = recipe();
    entries.push(Meta::new("source_uri", "not-a-uri"));
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_006));
}

#[test]
fn terminator_is_not_an_option() {
    let mut entries = recipe();
    entries.push(Meta::new("bldopt", "--"));
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_006));
}

#[test]
fn whitespace_in_option_name() {
    let mut entries = recipe();
    entries.push(Meta::new("bldopt", "--bad flag"));
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_006));
}

#[test]
fn numeric_option_name() {
    let mut entries = recipe();
    entries.push(Meta::new("bldopt", "--1bad"));
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_006));
}

#[test]
fn empty_flag_value() {
    let mut entries = recipe();
    entries.push(Meta::new("bldopt", "--features="));
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_006));
}

#[test]
fn non_ascii_argument() {
    let mut entries = recipe();
    entries.push(Meta::new("bldarg", "é"));
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_006));
}

#[test]
fn trailing_digest_newline() {
    let mut entries = recipe();
    entries[1].value.push('\n');
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_006));
}

#[test]
fn trailing_image_newline() {
    let mut entries = recipe();
    entries[0].value.push('\n');
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_006));
}

#[test]
fn regenerated_version_non_ascii() {
    let mut entries = recipe();
    entries.push(Meta::new("cliver", "é"));
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_006));
}

#[test]
fn regenerated_rust_version_non_ascii() {
    let mut entries = recipe();
    entries.push(Meta::new("rsver", "é"));
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_006));
}

#[test]
fn regenerated_sdk_non_ascii() {
    let mut entries = recipe();
    entries.push(Meta::new("rssdkver", "é"));
    assert!(parse_sep58_recipe(&entries).unwrap_err().is(BLDV_006));
}

#[test]
fn repeated_flags_remain_ordered() {
    let mut entries = recipe();
    entries.extend([
        Meta::new("bldarg", "contract"),
        Meta::new("bldarg", "build"),
        Meta::new("bldopt", "--features=a,b"),
        Meta::new("bldopt", "--features=c"),
        Meta::new("source_uri", "ipfs:bafy/archive.tar"),
    ]);
    let recipe = parse_sep58_recipe(&entries).unwrap().unwrap();
    assert_eq!(recipe.arguments, command());
    assert_eq!(recipe.options, ["--features=a,b", "--features=c"]);
    assert_eq!(recipe.source_uri.as_deref(), Some("ipfs:bafy/archive.tar"));
}

#[test]
fn custom_scheme() {
    let mut e = recipe();
    e.push(Meta::new("source_uri", "git+ssh://source"));
    assert_eq!(
        parse_sep58_recipe(&e)
            .unwrap()
            .unwrap()
            .source_uri
            .as_deref(),
        Some("git+ssh://source")
    );
}

#[test]
fn invalid_scheme_start() {
    let mut e = recipe();
    e.push(Meta::new("source_uri", "1git:source"));
    assert!(parse_sep58_recipe(&e).is_err());
}

#[test]
fn invalid_scheme_character() {
    let mut e = recipe();
    e.push(Meta::new("source_uri", "a@b:source"));
    assert!(parse_sep58_recipe(&e).is_err());
}

#[test]
fn empty_uri_body() {
    let mut e = recipe();
    e.push(Meta::new("source_uri", "git:"));
    assert!(parse_sep58_recipe(&e).is_err());
}

#[test]
fn embedded_zero_argument() {
    let mut e = recipe();
    e.push(Meta::new("bldarg", "build\0x"));
    assert!(parse_sep58_recipe(&e).is_err());
}
