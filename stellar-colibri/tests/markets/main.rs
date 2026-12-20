#[path = "../support/mod.rs"]
mod support;
use serde_json::json;
use stellar_colibri::{
    Amount, Client, ErrorCode, LocalSigner, NetworkConfig, Signers, TransactionConfig,
    TransactionFee, TransactionPlugin, asset::issued_asset, error::codes::*, markets::*,
    transaction as tx, wire, xdr::*,
};
use support::{Rpc, batch};
fn user() -> LocalSigner {
    LocalSigner::from_seed([3; 32])
}
fn issuer() -> LocalSigner {
    LocalSigner::from_seed([4; 32])
}
fn usd() -> Asset {
    issued_asset("USD", issuer().public_key()).unwrap()
}
fn cfg() -> TransactionConfig {
    TransactionConfig::signed_by(&user()).sequence(13)
}
fn both() -> TransactionConfig {
    cfg().with_signers(Signers::from(user()).with_keypair(issuer()))
}
fn client() -> Client {
    Rpc::default().client()
}
fn down() -> Rpc {
    let r = Rpc::default();
    r.push(Err(stellar_colibri::rpc::SERVER.failure()));
    r
}
fn reject() -> Rpc {
    Rpc::new([json!({"status":"TRY_AGAIN_LATER"})])
}
fn op(r: &Rpc, index: usize) -> Operation {
    let env = wire::from_base64(r.params(index)["transaction"].as_str().unwrap()).unwrap();
    tx::operations(&env)[0].clone()
}
struct Track;
impl TransactionPlugin for Track {
    fn id(&self) -> &str {
        "track"
    }
}
mod pool;
mod price;
mod sdex;
