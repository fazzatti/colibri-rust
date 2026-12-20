use stellar_colibri::{AccountId, network::MAINNET, sep1::*};
use tokio::sync::OnceCell;
const DOMAIN: &str = "ultracapital.xyz";
static DOCUMENT: OnceCell<StellarToml> = OnceCell::const_new();
async fn document() -> &'static StellarToml {
    DOCUMENT
        .get_or_init(|| async { StellarToml::from_domain(DOMAIN).await.unwrap() })
        .await
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn fetches_public_document() {
    let t = document().await;
    assert_eq!(t.domain(), Some(DOMAIN));
    assert!(!t.raw().is_empty())
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn semantic_version() {
    let t = document().await;
    let numbers = t
        .version
        .as_ref()
        .unwrap()
        .split('.')
        .map(str::parse::<u32>)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(numbers.len(), 3)
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn advertises_public_network() {
    assert_eq!(
        document().await.network_passphrase.as_deref(),
        Some(MAINNET)
    )
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn valid_stellar_signing_key() {
    document()
        .await
        .signing_key
        .as_ref()
        .unwrap()
        .parse::<AccountId>()
        .unwrap();
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn advertises_sep10() {
    let t = document().await;
    assert!(t.has_web_auth());
    let c = t.sep10_config().unwrap();
    assert!(c.web_auth_endpoint.starts_with("https://"));
    assert_eq!(c.signing_key.to_string(), t.signing_key.as_deref().unwrap())
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn secure_sep6_server() {
    let t = document().await;
    assert!(t.has_transfer_server());
    assert!(t.transfer_server.as_ref().unwrap().starts_with("https://"))
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn secure_sep24_server() {
    let t = document().await;
    assert!(t.has_transfer_server_sep24());
    assert!(
        t.transfer_server_sep24
            .as_ref()
            .unwrap()
            .starts_with("https://")
    )
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn accounts_are_public_keys() {
    let t = document().await;
    assert!(!t.accounts.is_empty());
    assert!(t.accounts.iter().all(|a| a.parse::<AccountId>().is_ok()))
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn organization_details() {
    let org = document().await.documentation.as_ref().unwrap();
    assert!(!org.org_name.as_ref().unwrap().is_empty());
    assert!(org.org_url.as_ref().unwrap().starts_with("https://"));
    assert!(
        org.org_logo
            .as_deref()
            .is_none_or(|s| s.starts_with("https://"))
    );
    assert!(
        org.org_official_email
            .as_deref()
            .is_none_or(|s| s.contains('@'))
    )
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn currency_metadata() {
    let t = document().await;
    assert!(!t.currencies.is_empty());
    assert!(t.currencies.iter().all(|c| {
        c.code.as_deref().is_some_and(|s| s.len() <= 12)
            && c.issuer
                .as_deref()
                .is_none_or(|s| s.parse::<AccountId>().is_ok())
            && c.status != Some(CurrencyStatus::Unknown)
            && c.image.as_deref().is_none_or(|s| s.starts_with("http"))
    }))
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn lookup_by_code() {
    let t = document().await;
    let actual = t.currencies.first().unwrap();
    let code = actual.code.as_deref().unwrap();
    assert_eq!(t.find_currency(code, None), Some(actual));
    assert!(actual.issuer.is_some())
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn live_currency_filter() {
    let t = document().await;
    assert!(
        t.currencies_by_status(CurrencyStatus::Live)
            .all(|c| c.status == Some(CurrencyStatus::Live))
    )
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn anchored_currency_metadata() {
    let t = document().await;
    assert!(
        t.currencies
            .iter()
            .filter(|c| c.is_asset_anchored == Some(true))
            .all(|c| c.anchor_asset.is_some()
                && c.anchor_asset_type
                    .is_some_and(|k| k != AnchorAssetType::Unknown))
    )
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn passes_validation() {
    document().await.validate(false).unwrap()
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn explicitly_disabled_validation() {
    let http = stellar_colibri::http::HttpClient::new().unwrap();
    let t = StellarToml::fetch(
        DOMAIN,
        &http,
        StellarTomlOptions {
            validate: false,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert!(t.raw().contains_key("VERSION"))
}
