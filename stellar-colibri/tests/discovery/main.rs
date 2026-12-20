#[path = "../support/mod.rs"]
mod support;
use serde_json::json;
use std::time::Duration;
use stellar_colibri::{
    AccountId, ColibriError, ContractId, async_trait,
    error::codes::*,
    http::{self, HttpClient, Request, Response, Transport, header},
    network::TESTNET,
    sep1::*,
};
use support::Http;
const KEY: &str = "GBXGQJWVLWOYHFLVTKWV5FGHA3LNYY2JQKM7OAJAUEQFU6LPCSEFVXON";
const KEY2: &str = "GCEZWKCA5VLDNRLN3RPRJMRZOX3Z6G5CHCGSNFHEYVXM3XOJMDS674JZ";
const ID: &str = "CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC";
const DOMAIN: &str = "example.org";
const MINIMAL: &str = "VERSION='2.0.0'";
const FULL: &str = r#"
VERSION = "2.0.0"
NETWORK_PASSPHRASE = "Test SDF Network ; September 2015"
FEDERATION_SERVER = "https://api.example.com/federation"
WEB_AUTH_ENDPOINT = "https://auth.example.com"
WEB_AUTH_FOR_CONTRACTS_ENDPOINT = "https://auth.example.com/sep45"
WEB_AUTH_CONTRACT_ID = "CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC"
SIGNING_KEY = "GBXGQJWVLWOYHFLVTKWV5FGHA3LNYY2JQKM7OAJAUEQFU6LPCSEFVXON"
URI_REQUEST_SIGNING_KEY = "GCEZWKCA5VLDNRLN3RPRJMRZOX3Z6G5CHCGSNFHEYVXM3XOJMDS674JZ"
HORIZON_URL = "https://horizon.example.com"
ACCOUNTS = ["GBXGQJWVLWOYHFLVTKWV5FGHA3LNYY2JQKM7OAJAUEQFU6LPCSEFVXON", "GCEZWKCA5VLDNRLN3RPRJMRZOX3Z6G5CHCGSNFHEYVXM3XOJMDS674JZ"]
TRANSFER_SERVER = "https://api.example.com/sep6"
TRANSFER_SERVER_SEP0024 = "https://api.example.com/sep24"
KYC_SERVER = "https://api.example.com/kyc"
DIRECT_PAYMENT_SERVER = "https://api.example.com/pay"
ANCHOR_QUOTE_SERVER = "https://api.example.com/quote"
FUTURE_FIELD = 42
[DOCUMENTATION]
ORG_NAME = "Test Organization"
ORG_URL = "https://example.com"
ORG_DESCRIPTION = "A test organization"
ORG_TWITTER = "testorg"
[[PRINCIPALS]]
name = "Jane Doe"
email = "jane@example.com"
[[CURRENCIES]]
code = "USD"
issuer = "GBXGQJWVLWOYHFLVTKWV5FGHA3LNYY2JQKM7OAJAUEQFU6LPCSEFVXON"
status = "live"
display_decimals = 2
name = "US Dollar"
is_asset_anchored = true
anchor_asset_type = "fiat"
anchor_asset = "USD"
[[CURRENCIES]]
code = "BTC"
issuer = "GCEZWKCA5VLDNRLN3RPRJMRZOX3Z6G5CHCGSNFHEYVXM3XOJMDS674JZ"
status = "live"
display_decimals = 7
[[VALIDATORS]]
ALIAS = "test-validator"
DISPLAY_NAME = "Test Validator"
PUBLIC_KEY = "GBXGQJWVLWOYHFLVTKWV5FGHA3LNYY2JQKM7OAJAUEQFU6LPCSEFVXON"
HOST = "core.example.com:11625"
"#;
fn full() -> StellarToml {
    StellarToml::from_string(FULL).unwrap()
}
fn minimal() -> StellarToml {
    StellarToml::from_string(MINIMAL).unwrap()
}
fn plain() -> StellarTomlOptions {
    StellarTomlOptions {
        allow_http: true,
        ..Default::default()
    }
}
fn unvalidated() -> StellarTomlOptions {
    StellarTomlOptions {
        validate: false,
        ..Default::default()
    }
}
fn server() -> Http {
    Http::new([Response::new(200, FULL)])
}
fn sep10() -> String {
    format!("WEB_AUTH_ENDPOINT='https://api.example.com/auth'\nSIGNING_KEY='{KEY}'")
}
fn sep45() -> String {
    format!(
        "WEB_AUTH_FOR_CONTRACTS_ENDPOINT='https://api.example.com/contracts'\nSIGNING_KEY='{KEY}'\nWEB_AUTH_CONTRACT_ID='{ID}'"
    )
}
mod document;
mod domain;
mod fetch;
