use super::*;
fn module(sections: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = b"\0asm\x01\0\0\0".to_vec();
    for section in sections {
        let name = "contractmetav0";
        let len = 1 + name.len() + section.len();
        assert!(len < 128);
        bytes.extend([0, len as u8, name.len() as u8]);
        bytes.extend(name.as_bytes());
        bytes.extend(section);
    }
    bytes
}
fn meta(key: &str, value: &str) -> Vec<u8> {
    wire::encode(&ScMetaEntry::ScMetaV0(ScMetaV0 {
        key: key.try_into().unwrap(),
        val: value.try_into().unwrap(),
    }))
    .unwrap()
}

#[test]
fn fixture_sha256() {
    assert_eq!(sha256_hex(WASM), reference()["upgradeable-v1"]["sha256"]);
}

#[test]
fn same_bytes() {
    assert!(compare_wasm_bytes(HELLO, HELLO));
}

#[test]
fn length_differs() {
    assert!(!compare_wasm_bytes(b"ab", b"abc"));
}

#[test]
fn same_length_different_value() {
    assert!(!compare_wasm_bytes(b"abc", b"adc"));
}

#[test]
fn empty_bytes() {
    assert!(compare_wasm_bytes(&[], &[]));
}

#[test]
fn first_marked_section_wins() {
    let wasm = module(&[
        meta("name", "first"),
        meta("cliver", "1"),
        meta("cliver", "2"),
    ]);
    let d = extract_contract_metadata_sections(&wasm).unwrap();
    assert_eq!(d.selected_section, Some(1));
    assert_eq!(d.entries, [Meta::new("cliver", "1")]);
    assert_eq!(d.sections.len(), 3);
}

#[test]
fn cli_and_source_metadata_match_deno() {
    let m = extract_contract_metadata_sections(WASM).unwrap();
    assert_eq!(json!(m), reference()["upgradeable-v1"]["metadata"]);
}

#[test]
fn second_fixture_matches_deno() {
    assert_eq!(
        json!(extract_contract_metadata_sections(V2).unwrap()),
        reference()["upgradeable-v2"]["metadata"]
    );
}

#[test]
fn public_example_matches_deno() {
    let metadata = extract_contract_metadata_sections(HELLO).unwrap();
    assert_eq!(
        json!(metadata),
        reference()["public-source-hello-world"]["metadata"]
    );
}

#[test]
fn empty_section_keeps_original_indices() {
    let wasm = module(&[vec![], meta("name", "1"), vec![], meta("name", "3"), vec![]]);
    let m = extract_contract_metadata_sections(&wasm).unwrap();
    assert_eq!(m.sections.len(), 2);
    assert_eq!(m.selected_section, Some(3));
    assert_eq!(m.entries, [Meta::new("name", "3")]);
}

#[test]
fn no_metadata() {
    let m = extract_contract_metadata_sections(&module(&[])).unwrap();
    assert_eq!(m.selected_section, None);
    assert!(m.entries.is_empty());
    assert!(m.sections.is_empty());
}

#[test]
fn invalid_module() {
    assert!(extract_contract_metadata(&[1, 2]).unwrap_err().is(BLDV_003));
}

#[test]
fn truncated_section_reports_its_index() {
    let bytes = module(&[meta("cliver", "1"), vec![0, 0, 0, 0]]);
    let e = extract_contract_metadata(&bytes).unwrap_err();
    assert!(e.is(BLDV_004));
    assert_eq!(e.data().unwrap()["section"], 1);
}

#[test]
fn nonzero_padding() {
    let mut bad = meta("a", "b");
    *bad.last_mut().unwrap() = 1;
    let e = extract_contract_metadata(&module(&[bad])).unwrap_err();
    assert!(e.is(BLDV_004));
}

#[test]
fn regenerator_is_not_a_recipe() {
    assert!(!has_sep58_metadata(&[Meta::new("rsver", "1.95")]));
}

#[test]
fn build_argument_counts() {
    assert!(has_sep58_metadata(&[Meta::new("bldarg", "contract")]));
}

#[test]
fn detects_source_only() {
    assert!(has_sep58_metadata(&[Meta::new(
        "source_uri",
        "https://example.com"
    )]));
}

#[test]
fn redact_credential_query_and_userinfo() {
    let entries = [
        Meta::new(
            "source_uri",
            "https://a:pwd@example.com/source.tgz?token=hidden&ref=v1",
        ),
        Meta::new("name", "hello"),
    ];
    let data = metadata_entries_for_evidence(&entries);
    assert_eq!(
        data[0].value,
        "https://example.com/source.tgz?token=%3Credacted%3E&ref=v1"
    );
    assert_eq!(data[1], entries[1]);
    assert!(entries[0].value.contains("hidden"));
}

#[test]
fn invalid_uri() {
    let data = metadata_entries_for_evidence(&[Meta::new("source_uri", "not a url")]);
    assert_eq!(data[0].value, "<invalid-uri>");
}

#[test]
fn versioned_sha256() {
    assert_eq!(sha256_hex(V2), reference()["upgradeable-v2"]["sha256"]);
}

#[test]
fn public_sha256() {
    assert_eq!(
        sha256_hex(HELLO),
        reference()["public-source-hello-world"]["sha256"]
    );
}
