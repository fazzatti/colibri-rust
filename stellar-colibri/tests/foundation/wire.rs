use serde_json::Value;
use stellar_colibri::{helpers::*, network::TESTNET, strkey::account_id, wire::*, xdr::*};
fn ledger() -> Value {
    serde_json::from_str(include_str!(
        "../../../verification/fixtures/ledgers/xdr_lcm-v0_30000000.json"
    ))
    .unwrap()
}

#[test]
fn canonical_id_from_zero_seed() {
    let source = ed25519_dalek::SigningKey::from_bytes(&[0; 32])
        .verifying_key()
        .to_bytes();
    let id =
        calculate_contract_id(TESTNET, &ScAddress::Account(account_id(source)), [0; 32]).unwrap();
    assert_eq!(
        id.to_string(),
        "CCR4Y5HVH4S47RK4Y6XEPJRPW5VZSKYKUDI3FM6I7HML2TGLQRR73BDQ"
    );
}

#[test]
fn salt_slice_ignores_surrounding_bytes() {
    let source = ed25519_dalek::SigningKey::from_bytes(&[0; 32])
        .verifying_key()
        .to_bytes();
    let mut buf = [0; 40];
    buf[4..36].fill(7);
    let id = calculate_contract_id(
        TESTNET,
        &ScAddress::Account(account_id(source)),
        buf[4..36].try_into().unwrap(),
    )
    .unwrap();
    assert_eq!(
        id.to_string(),
        "CCEYIISWJXNZVSDEUXPIZMTGKBIGY34XFTZ4DNEAO4FKCYT4POI4T3SS"
    );
}

#[test]
fn salts_are_independent() {
    let first = generate_random_salt();
    let second = generate_random_salt();
    assert_eq!(first.len(), 32);
    assert_ne!(first, second);
}

#[test]
fn typed_xdr_passes_through() {
    assert_eq!(
        XdrInput::Value(ScVal::U32(42)).resolve().unwrap(),
        ScVal::U32(42)
    );
}

#[test]
fn reads_ledger_metadata() {
    let record = ledger();
    let encoded = record["metadataXdr"].as_str().unwrap();
    let typed: LedgerCloseMeta = XdrInput::Base64(encoded).resolve().unwrap();
    assert!(matches!(typed, LedgerCloseMeta::V0(_)));
    assert_eq!(base64(&typed).unwrap(), encoded);
}

#[test]
fn reads_ledger_header() {
    let record = ledger();
    let encoded = record["headerXdr"].as_str().unwrap();
    let h: LedgerHeaderHistoryEntry = from_base64(encoded).unwrap();
    assert_eq!(h.header.ledger_seq, 30000000);
    assert_eq!(hex::encode(h.hash.0), record["hash"]);
}

#[test]
fn decodes_xdr_from_slice() {
    let raw = encode(&ScVal::Bool(true)).unwrap();
    assert_eq!(
        XdrInput::<ScVal>::Bytes(&raw).resolve().unwrap(),
        ScVal::Bool(true)
    );
}

#[test]
fn reports_bad_base64() {
    assert_eq!(from_base64::<ScVal>("!!!").unwrap_err().code, "HLP_XDR_09");
}

#[test]
fn rejects_corrupt_data() {
    assert_eq!(decode::<ScVal>([255; 4]).unwrap_err().code, "HLP_XDR_09");
}

#[test]
fn xdr_error_includes_inferred_type() {
    let err = decode::<Uint256>([0, 0]).unwrap_err();
    assert!(
        err.data().unwrap()["xdrType"]
            .as_str()
            .unwrap()
            .ends_with("Uint256")
    );
}

#[test]
fn preserves_native_xdr_failure() {
    let err = decode::<ScVal>([0_u8; 1]).unwrap_err();
    assert!(std::error::Error::source(&err).unwrap().is::<Error>());
}

#[test]
fn soft_serialization_succeeds() {
    assert_eq!(soft_xdr(|| base64(&ScVal::Void)), "AAAAAQ==");
}

#[test]
fn soft_serialization_recovers() {
    assert_eq!(soft_xdr(|| Err(())), "Failed to convert to XDR");
}

#[test]
fn rejects_trailing_bytes() {
    let mut bytes = encode(&ScVal::Void).unwrap();
    bytes.push(1);
    assert!(decode::<ScVal>(bytes).is_err());
}

#[test]
fn native_asset_contract_binds_to_network() {
    let a = asset_contract_id(TESTNET, &Asset::Native).unwrap();
    assert_ne!(a, asset_contract_id("other", &Asset::Native).unwrap());
}
#[test]
fn resolves_encoded_void() {
    let value = XdrInput::<ScVal>::Base64("AAAAAQ==").resolve().unwrap();
    assert_eq!(value, ScVal::Void);
}

#[test]
fn deeply_nested_values_hit_protocol_depth_budget() {
    let mut val = ScVal::Void;
    for _ in 0..50 {
        val = ScVal::Vec(Some(ScVec(vec![val].try_into().unwrap())));
    }
    assert_eq!(encode(&val).unwrap_err().code, "HLP_XDR_09");
    assert_eq!(base64(&val).unwrap_err().code, "HLP_XDR_09");
}
