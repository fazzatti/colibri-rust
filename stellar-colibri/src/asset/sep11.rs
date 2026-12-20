use super::*;
use crate::wire::diagnostics;
/// Construct an issued asset. XLM with an issuer is an issued token.
pub fn issued_asset(code: &str, issuer: AccountId) -> Result<Asset> {
    if !(1..=12).contains(&code.len()) || !code.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err(STAS_001.data(json!({"code":code})));
    }
    let mut bytes = [0; 12];
    bytes[..code.len()].copy_from_slice(code.as_bytes());
    if code.len() <= 4 {
        let mut short = [0; 4];
        short.copy_from_slice(&bytes[..4]);
        Ok(Asset::CreditAlphanum4(AlphaNum4 {
            asset_code: AssetCode4(short),
            issuer,
        }))
    } else {
        Ok(Asset::CreditAlphanum12(AlphaNum12 {
            asset_code: AssetCode12(bytes),
            issuer,
        }))
    }
}
fn code_text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace('\0', "")
}
/// Return `XLM` or the issued asset code without XDR padding.
pub fn asset_code(asset: &Asset) -> String {
    match asset {
        Asset::Native => "XLM".into(),
        Asset::CreditAlphanum4(v) => code_text(&v.asset_code.0),
        Asset::CreditAlphanum12(v) => code_text(&v.asset_code.0),
    }
}
/// Return the issuing account for either credit asset variant.
pub fn asset_issuer(asset: &Asset) -> Option<&AccountId> {
    match asset {
        Asset::Native => None,
        Asset::CreditAlphanum4(v) => Some(&v.issuer),
        Asset::CreditAlphanum12(v) => Some(&v.issuer),
    }
}
/// Convert a protocol asset to the corresponding trustline discriminant.
pub fn trustline_asset(asset: &Asset) -> TrustLineAsset {
    match asset {
        Asset::Native => TrustLineAsset::Native,
        Asset::CreditAlphanum4(v) => TrustLineAsset::CreditAlphanum4(v.clone()),
        Asset::CreditAlphanum12(v) => TrustLineAsset::CreditAlphanum12(v.clone()),
    }
}
/// Convert a protocol asset to the change-trust operation type.
pub fn change_trust_asset(asset: &Asset) -> ChangeTrustAsset {
    match asset {
        Asset::Native => ChangeTrustAsset::Native,
        Asset::CreditAlphanum4(v) => ChangeTrustAsset::CreditAlphanum4(v.clone()),
        Asset::CreditAlphanum12(v) => ChangeTrustAsset::CreditAlphanum12(v.clone()),
    }
}
/// Recognize exactly the SEP-11 literal `native`.
pub fn is_native_canonical(text: &str) -> bool {
    text == "native"
}
/// Validate a canonical asset passed through a JSON interface.
pub fn is_canonical_value(value: &serde_json::Value) -> bool {
    value.as_str().is_some_and(is_canonical)
}
/// Validate a complete native or issued SEP-11 asset string.
pub fn is_canonical(text: &str) -> bool {
    parse_canonical(text).is_ok()
}
/// Parse `native` or `CODE:ISSUER` and check the code and account encoding.
pub fn parse_canonical(text: &str) -> Result<Asset> {
    if is_native_canonical(text) {
        return Ok(Asset::Native);
    }
    let invalid = || STAS_014.data(json!({"canonical":text}));
    let (code, issuer) = text.split_once(':').ok_or_else(invalid)?;
    let key = issuer.parse().map_err(|_| invalid())?;
    issued_asset(code, key).map_err(|_| invalid())
}
/// Format a Stellar asset using SEP-11.
pub fn canonical(asset: &Asset) -> String {
    match asset_issuer(asset) {
        Some(issuer) => format!("{}:{issuer}", asset_code(asset)),
        None => "native".to_owned(),
    }
}
/// Validate and combine an asset code and optional issuer. Native XLM needs no issuer.
pub fn canonical_from_parts(code: &str, issuer: Option<&str>) -> Result<String> {
    match issuer {
        None if matches!(code, "XLM" | "native") => Ok("native".into()),
        None | Some("") => Err(AST_SEP11_001.data(json!({"code":code}))),
        Some(id) => parse_canonical(&format!("{code}:{id}")).map(|a| canonical(&a)),
    }
}
/// Classic trustlines use a pool StrKey, whereas change-trust operations
/// carry the complete parameters in canonical XDR.
pub fn parse_trustline_asset(asset: &TrustLineAsset) -> String {
    match asset {
        TrustLineAsset::Native => "native".into(),
        TrustLineAsset::CreditAlphanum4(v) => canonical(&Asset::CreditAlphanum4(v.clone())),
        TrustLineAsset::CreditAlphanum12(v) => canonical(&Asset::CreditAlphanum12(v.clone())),
        TrustLineAsset::PoolShare(id) => format!("pool:{id}"),
    }
}
/// Format change-trust assets, retaining pool parameters as hexadecimal XDR.
pub fn parse_change_trust_asset(asset: &ChangeTrustAsset) -> Result<String> {
    match asset {
        ChangeTrustAsset::Native => Ok("native".into()),
        ChangeTrustAsset::CreditAlphanum4(v) => Ok(canonical(&Asset::CreditAlphanum4(v.clone()))),
        ChangeTrustAsset::CreditAlphanum12(v) => Ok(canonical(&Asset::CreditAlphanum12(v.clone()))),
        ChangeTrustAsset::PoolShare(p) => {
            crate::wire::encode(p).map(|b| format!("pool:{}", hex::encode(b)))
        }
    }
}
/// Decode binary asset XDR and return its canonical representation.
pub fn parse_asset_xdr(bytes: &[u8]) -> Result<String> {
    crate::wire::decode(bytes)
        .map(|a| canonical(&a))
        .map_err(|e| diagnostics::asset(&diagnostics::discriminant(bytes)).with_cause(e))
}
/// Decode change-trust asset XDR including complete liquidity pool parameters.
pub fn parse_change_trust_asset_xdr(bytes: &[u8]) -> Result<String> {
    crate::wire::decode(bytes)
        .map_err(|e| {
            diagnostics::change_trust_asset(&diagnostics::discriminant(bytes)).with_cause(e)
        })
        .and_then(|a| parse_change_trust_asset(&a))
}
/// Decode trustline asset XDR, using the pool StrKey for shares.
pub fn parse_trustline_asset_xdr(bytes: &[u8]) -> Result<String> {
    crate::wire::decode(bytes)
        .map(|a| parse_trustline_asset(&a))
        .map_err(|e| diagnostics::trustline_asset(&diagnostics::discriminant(bytes)).with_cause(e))
}
