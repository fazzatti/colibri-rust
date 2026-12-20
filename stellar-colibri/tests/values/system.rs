use stellar_colibri::{error::codes::*, values::*};

#[test]
fn a_storage_key_is_distinct_from_void() {
    assert_eq!(
        LedgerKeyContractInstance.to_scval().unwrap(),
        ScVal::LedgerKeyContractInstance
    );
}

#[test]
fn rejects_a_void_storage_key() {
    assert!(
        LedgerKeyContractInstance::from_scval(&ScVal::Void)
            .unwrap_err()
            .is(SV_002)
    );
}

#[test]
fn storage_key_is_payload_free() {
    let bytes = LedgerKeyContractInstance.to_xdr().unwrap();
    assert_eq!(bytes.len(), 4);
    assert_eq!(
        LedgerKeyContractInstance::from_xdr(&bytes).unwrap(),
        LedgerKeyContractInstance
    );
}

#[test]
fn typed_storage_key_cannot_be_passed_to_guest() {
    assert!(
        require_contract_value(&LedgerKeyContractInstance.to_scval().unwrap())
            .unwrap_err()
            .is(SV_001)
    );
}

#[test]
fn executable_tag_text_is_borrowed() {
    let tag = ExecutableTag::new("current");
    assert_eq!(tag.as_str().unwrap(), "current");
}

#[test]
fn executable_tag_preserves_invalid_utf8() {
    let tag = ExecutableTag::new([0xff, 0, 0xc2]);
    let raw = tag.to_base64().unwrap();
    let decoded = ExecutableTag::from_base64(&raw).unwrap();
    assert_eq!(decoded.0, [0xff, 0, 0xc2]);
    assert!(decoded.as_str().is_err());
}

#[test]
fn executable_tag_is_distinct_from_a_string() {
    let raw = string("current").unwrap();
    assert!(ExecutableTag::from_scval(&raw).unwrap_err().is(SV_002));
}

#[test]
fn typed_executable_tag_cannot_be_passed_to_guest() {
    let tag = ExecutableTag::new("test");
    assert!(
        require_contract_value(&tag.to_scval().unwrap())
            .unwrap_err()
            .is(SV_001)
    );
}
