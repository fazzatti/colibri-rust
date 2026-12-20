use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use stellar_colibri::{
    error::codes::*,
    identicon::*,
    strkey::{account_id, muxed_account, public_key},
    xdr::{ContractId, Hash},
};
const KEY: &str = "GALAXYVOIDAOPZTDLHILAJQKCVVFMD4IKLXLSZV5YHO7VY74IWZILUTO";
const OTHER: &str = "GBIDGDSVQXAHGZNOETS7ADUMWCDSQJU4R53EZRK6ONP3BA42UJL5PAHR";
fn contract(key: &str) -> String {
    ContractId(Hash(public_key(&key.parse().unwrap()))).to_string()
}
fn corpus() -> Value {
    serde_json::from_str(include_str!(
        "../../../verification/fixtures/identicon/vectors.json"
    ))
    .unwrap()
}
fn rows(icon: &Identicon) -> Value {
    json!(icon.matrix().map(|r| {
        r.map(|b| if b { '1' } else { '0' })
            .iter()
            .collect::<String>()
    }))
}
fn icon() -> Identicon {
    Identicon::new(KEY).unwrap()
}
fn hues() -> impl Iterator<Item = String> {
    (0..=255).map(|hue| {
        let mut b = [0; 32];
        b[1] = hue;
        account_id(b).to_string()
    })
}
mod identity;
mod invalid;
mod render;
