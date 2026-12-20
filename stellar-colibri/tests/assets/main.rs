#[path = "../support/mod.rs"]
mod support;
use serde_json::{Value, json};
use stellar_colibri::{
    Amount, Client, ErrorCode, LocalSigner, NetworkConfig, Signers, TransactionConfig,
    TransactionPlugin, asset::*, error::codes::*, ledger::keys, memoize::MemoizePolicy,
    transaction as tx, values, wire, xdr::*,
};
use support::{Rpc, account, batch, pending, submitted};
fn client() -> Client {
    Rpc::default().client()
}
fn user() -> LocalSigner {
    LocalSigner::from_seed([1; 32])
}
fn issuer() -> LocalSigner {
    LocalSigner::from_seed([2; 32])
}
fn id() -> ContractId {
    ContractId(Hash([4; 32]))
}
fn other() -> AccountId {
    LocalSigner::from_seed([3; 32]).public_key()
}
fn cfg() -> TransactionConfig {
    TransactionConfig::signed_by(&user()).sequence(5)
}
fn both() -> TransactionConfig {
    cfg().with_signers(Signers::from(user()).with_keypair(issuer()))
}
fn usd() -> Asset {
    issued_asset("USD", issuer().public_key()).unwrap()
}
fn native() -> StellarAsset {
    client().native_xlm()
}
fn issued() -> StellarAsset {
    client().asset(usd())
}
fn token() -> Sep41TokenContract {
    client().token(id())
}
fn sac() -> StellarAssetContract {
    issued().to_contract().unwrap()
}
fn strval(s: &str) -> ScVal {
    values::string(s).unwrap()
}
fn user_val() -> ScVal {
    ScVal::Address(user().address())
}
fn other_val() -> ScVal {
    ScVal::Address(ScAddress::Account(other()))
}
fn muxed() -> ScAddress {
    ScAddress::MuxedAccount(MuxedEd25519Account {
        id: 42,
        ed25519: Uint256([0; 32]),
    })
}
fn sim(v: ScVal) -> Value {
    let data = SorobanTransactionData {
        resource_fee: 400,
        ..Default::default()
    };
    json!({"latestLedger":30,"minResourceFee":"400","transactionData":wire::base64(&data).unwrap(),"results":[{"auth":[],"xdr":wire::base64(&v).unwrap()}]})
}
fn no_return() -> Value {
    let mut value = sim(ScVal::Void);
    value["results"] = json!([]);
    value
}
fn invoke(v: ScVal) -> Rpc {
    Rpc::new([
        sim(v.clone()),
        json!({"sequence":31}),
        pending(),
        submitted(&TransactionEnvelope::default(), v),
    ])
}
fn operation(rpc: &Rpc, i: usize) -> Operation {
    let env = wire::from_base64(rpc.params(i)["transaction"].as_str().unwrap()).unwrap();
    tx::operations(&env)[0].clone()
}
fn called(rpc: &Rpc, i: usize) -> InvokeContractArgs {
    let OperationBody::InvokeHostFunction(body) = operation(rpc, i).body else {
        panic!()
    };
    let HostFunction::InvokeContract(call) = body.host_function else {
        panic!()
    };
    call
}
fn rejected() -> Value {
    json!({"status":"TRY_AGAIN_LATER"})
}
fn line(flags: u32) -> LedgerEntryData {
    LedgerEntryData::Trustline(TrustLineEntry {
        account_id: user().public_key(),
        asset: trustline_asset(&usd()),
        balance: 55,
        flags,
        ..Default::default()
    })
}
mod classic;
mod memoize;
mod method_names;
mod predicates;
mod sac;
mod sep11;
mod token;
mod wire_identity;
