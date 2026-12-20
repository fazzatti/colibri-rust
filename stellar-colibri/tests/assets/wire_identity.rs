use super::*;
use stellar_colibri::strkey::{muxed_account, parse_account_id, parse_muxed_account};

#[test]
fn issued_named_xlm() {
    let asset = issued_asset("XLM", other()).unwrap();
    let text = format!("XLM:{}", other());
    assert_eq!(canonical(&asset), text);
    assert_eq!(parse_trustline_asset(&trustline_asset(&asset)), text);
    assert_eq!(
        parse_change_trust_asset(&change_trust_asset(&asset)).unwrap(),
        text
    );
}

#[test]
fn issued_named_native() {
    let asset = issued_asset("native", other()).unwrap();
    let text = format!("native:{}", other());
    assert_eq!(canonical(&asset), text);
    assert_eq!(parse_trustline_asset(&trustline_asset(&asset)), text);
    assert_eq!(
        parse_change_trust_asset(&change_trust_asset(&asset)).unwrap(),
        text
    );
}

#[test]
fn native_asset() {
    assert_eq!(
        parse_asset_xdr(&wire::encode(&Asset::Native).unwrap()).unwrap(),
        "native"
    )
}

#[test]
fn account_encoding() {
    assert_eq!(
        parse_account_id(&wire::encode(&other()).unwrap())
            .unwrap()
            .to_string(),
        other().to_string()
    )
}

#[test]
fn account_key_bytes() {
    let mut bytes = vec![0; 4];
    bytes.extend([7; 32]);
    assert_eq!(
        parse_account_id(&bytes).unwrap(),
        stellar_colibri::strkey::account_id([7; 32])
    )
}

#[test]
fn credit_four() {
    assert_eq!(
        parse_asset_xdr(&wire::encode(&usd()).unwrap()).unwrap(),
        canonical(&usd())
    )
}

#[test]
fn credit_twelve() {
    let a = issued_asset("EXAMPLE", other()).unwrap();
    assert_eq!(
        parse_asset_xdr(&wire::encode(&a).unwrap()).unwrap(),
        canonical(&a)
    )
}

#[test]
fn padded() {
    let a = Asset::CreditAlphanum12(AlphaNum12 {
        issuer: other(),
        asset_code: AssetCode12(*b"USD\0\0\0\0\0\0\0\0\0"),
    });
    assert_eq!(asset_code(&a), "USD")
}

#[test]
fn unknown_asset() {
    assert!(parse_asset_xdr(&[0xff; 4]).unwrap_err().is(HLP_XDR_05))
}

#[test]
fn change_native() {
    assert_eq!(
        parse_change_trust_asset(&ChangeTrustAsset::Native).unwrap(),
        "native"
    )
}

#[test]
fn change_short() {
    assert_eq!(
        parse_change_trust_asset(&change_trust_asset(&usd())).unwrap(),
        canonical(&usd())
    )
}

#[test]
fn change_long() {
    let a = issued_asset("EXAMPLE", other()).unwrap();
    assert_eq!(
        parse_change_trust_asset(&change_trust_asset(&a)).unwrap(),
        canonical(&a)
    )
}

#[test]
fn change_padded() {
    let a = ChangeTrustAsset::CreditAlphanum4(AlphaNum4 {
        issuer: other(),
        asset_code: AssetCode4(*b"A\0\0\0"),
    });
    assert_eq!(
        parse_change_trust_asset(&a).unwrap(),
        format!("A:{}", other())
    )
}

#[test]
fn change_pool() {
    let p = LiquidityPoolParameters::LiquidityPoolConstantProduct(
        LiquidityPoolConstantProductParameters {
            asset_a: Asset::Native,
            asset_b: usd(),
            fee: 30,
        },
    );
    assert_eq!(
        parse_change_trust_asset(&ChangeTrustAsset::PoolShare(p.clone())).unwrap(),
        format!("pool:{}", hex::encode(wire::encode(&p).unwrap()))
    );
}

#[test]
fn unknown_change() {
    assert!(
        parse_change_trust_asset_xdr(&[0xff; 4])
            .unwrap_err()
            .is(HLP_XDR_06)
    )
}

#[test]
fn typed_change() {
    let a = change_trust_asset(&usd());
    assert_eq!(
        parse_change_trust_asset_xdr(&wire::encode(&a).unwrap()).unwrap(),
        canonical(&usd())
    )
}

#[test]
fn ordinary_account() {
    let a = MuxedAccount::from(other());
    assert_eq!(
        parse_muxed_account(&wire::encode(&a).unwrap())
            .unwrap()
            .to_string(),
        other().to_string()
    )
}

#[test]
fn muxed_id() {
    let a = muxed_account(&other(), u64::MAX);
    assert_eq!(
        parse_muxed_account(&wire::encode(&a).unwrap())
            .unwrap()
            .to_string(),
        a.to_string()
    )
}

#[test]
fn unknown_account() {
    assert!(parse_muxed_account(&[0xff; 4]).unwrap_err().is(HLP_XDR_07))
}

#[test]
fn trust_native() {
    assert_eq!(parse_trustline_asset(&TrustLineAsset::Native), "native")
}

#[test]
fn trust_alpha() {
    assert_eq!(
        parse_trustline_asset_xdr(&wire::encode(&trustline_asset(&usd())).unwrap()).unwrap(),
        canonical(&usd())
    )
}

#[test]
fn trust_pool() {
    let id = PoolId(Hash([6; 32]));
    assert_eq!(
        parse_trustline_asset(&TrustLineAsset::PoolShare(id.clone())),
        format!("pool:{id}")
    )
}

#[test]
fn unknown_trustline() {
    assert!(
        parse_trustline_asset_xdr(&[0xff; 4])
            .unwrap_err()
            .is(HLP_XDR_12)
    )
}
#[test]
fn missing_discriminant_is_reported() {
    let e = parse_asset_xdr(&[]).unwrap_err();
    assert!(e.is(HLP_XDR_05));
    assert_eq!(e.data().unwrap()["assetType"], "missing")
}

#[test]
fn issuerless_xlm_matches_native_and_wire_identity() {
    assert_eq!(canonical_from_parts("XLM", None).unwrap(), "native");
    assert_eq!(canonical_from_parts("native", None).unwrap(), "native");
    assert_eq!(canonical(&Asset::Native), "native");
}
