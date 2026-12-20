use super::*;

#[test]
fn native_string() {
    assert!(is_canonical("native"))
}

#[test]
fn asset_string() {
    assert!(is_canonical(&format!("USD:{}", issuer().public_key())))
}

#[test]
fn four_characters() {
    assert!(is_canonical(&format!("USDC:{}", issuer().public_key())))
}

#[test]
fn twelve_characters() {
    assert!(is_canonical(&format!(
        "ABCDEFGHIJKL:{}",
        issuer().public_key()
    )))
}

#[test]
fn one_character() {
    assert!(is_canonical(&format!("A:{}", issuer().public_key())))
}

#[test]
fn thirteen_characters() {
    assert!(!is_canonical(&format!(
        "ABCDEFGHIJKLM:{}",
        issuer().public_key()
    )))
}

#[test]
fn empty_code() {
    assert!(!is_canonical(&format!(":{}", issuer().public_key())))
}

#[test]
fn invalid_issuer() {
    assert!(!is_canonical("USD:GARBAGE"))
}

#[test]
fn missing_separator() {
    assert!(!is_canonical("USD"))
}

#[test]
fn extra_separator() {
    assert!(!is_canonical(&format!("USD:{}:1", issuer().public_key())))
}

#[test]
fn invalid_characters() {
    assert!(!is_canonical(&format!("U-D:{}", issuer().public_key())))
}

#[test]
fn contract_issuer() {
    assert!(!is_canonical(&format!("USD:{}", id())))
}

#[test]
fn parse_native() {
    assert_eq!(parse_canonical("native").unwrap(), Asset::Native)
}

#[test]
fn parse_credit() {
    assert_eq!(
        parse_canonical(&format!("USD:{}", issuer().public_key())).unwrap(),
        usd()
    )
}

#[test]
fn parse_long() {
    let raw = format!("ABCDef123456:{}", issuer().public_key());
    let asset = parse_canonical(&raw).unwrap();
    assert_eq!(canonical(&asset), raw);
    assert!(matches!(
        trustline_asset(&asset),
        TrustLineAsset::CreditAlphanum12(_)
    ));
    assert!(matches!(
        change_trust_asset(&asset),
        ChangeTrustAsset::CreditAlphanum12(_)
    ));
    assert_eq!(asset_issuer(&asset), Some(&issuer().public_key()));
}

#[test]
fn native_predicate() {
    assert!(is_native_canonical("native"))
}

#[test]
fn credit_predicate() {
    assert!(!is_native_canonical(&canonical(&usd())))
}

#[test]
fn xlm_alias() {
    assert_eq!(canonical_from_parts("XLM", None).unwrap(), "native")
}

#[test]
fn native_parts() {
    assert_eq!(canonical_from_parts("native", None).unwrap(), "native")
}

#[test]
fn credit_parts() {
    let key = issuer().public_key().to_string();
    assert_eq!(
        canonical_from_parts("XLM", Some(&key)).unwrap(),
        format!("XLM:{key}")
    );
}

#[test]
fn missing_issuer() {
    assert!(
        canonical_from_parts("USD", None)
            .unwrap_err()
            .is(AST_SEP11_001)
    )
}

#[test]
fn empty_issuer() {
    assert!(
        canonical_from_parts("USD", Some(""))
            .unwrap_err()
            .is(AST_SEP11_001)
    )
}

#[test]
fn native_trust_types() {
    assert_eq!(trustline_asset(&Asset::Native), TrustLineAsset::Native);
    assert_eq!(change_trust_asset(&Asset::Native), ChangeTrustAsset::Native)
}

#[test]
fn non_ascii() {
    assert!(issued_asset("É", other()).unwrap_err().is(STAS_001))
}

#[test]
fn json_number() {
    assert!(!is_canonical_value(&json!(123)))
}

#[test]
fn json_null() {
    assert!(!is_canonical_value(&Value::Null))
}

#[test]
fn missing_field() {
    assert!(!is_canonical_value(&json!({})["asset"]))
}

#[test]
fn object() {
    assert!(!is_canonical_value(&json!({})))
}

#[test]
fn json_native() {
    assert!(is_canonical_value(&json!("native")))
}

#[test]
fn exact_four_byte_code_uses_the_short_xdr_arm() {
    let key = issuer().public_key();
    let asset = parse_canonical(&format!("USDC:{key}")).unwrap();
    let Asset::CreditAlphanum4(short) = asset else {
        panic!("Expected a four-byte credit asset")
    };
    assert_eq!(short.asset_code.0, *b"USDC");
    assert_eq!(short.issuer, key);
}
