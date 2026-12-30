use serde_json::json;
use stellar_colibri::{
    Client, DeployOptions, Ledger, LocalSigner, TransactionConfig, TransactionFee,
};
use stellar_colibri_testkit::env::{xdr::*, *};

const WASM: &[u8] = include_bytes!("../../examples/contract/contract/counter.wasm");

fn network() -> StellarEnv {
    StellarEnv::with_config(EnvConfig {
        timestamp: 1_700_000_000,
        ..EnvConfig::default()
    })
    .unwrap()
}
fn key(n: u8) -> LocalSigner {
    LocalSigner::from_seed([n; 32])
}
fn id(n: u8) -> AccountId {
    key(n).public_key()
}
fn cfg(n: u8) -> TransactionConfig {
    TransactionConfig::signed_by(&key(n))
        .fee(TransactionFee::Base(100))
        .timeout(120)
}
fn op(body: OperationBody) -> Operation {
    Operation {
        source_account: None,
        body,
    }
}
fn payment(to: u8, amount: i64) -> Operation {
    op(OperationBody::Payment(PaymentOp {
        destination: id(to).into(),
        asset: Asset::Native,
        amount,
    }))
}

async fn exercise(env: &StellarEnv, c: &Client) {
    c.fund(&id(1)).await.unwrap();
    c.fund(&id(2)).await.unwrap();
    let start = env.balance(&id(2)).unwrap();
    let r = c
        .classic(cfg(1).operation(payment(2, 10_000_000)))
        .await
        .unwrap();
    assert_eq!(r.fee_charged, 100);
    assert_eq!(env.balance(&id(2)), Some(start + 10_000_000));
    assert_eq!(env.balance(&id(1)), Some(start - 10_000_100));
    let mut contract = c.wasm(WASM);
    contract.load_spec_from_wasm().unwrap();
    contract.upload_wasm(cfg(1)).await.unwrap();
    contract
        .deploy(cfg(1), DeployOptions::default().salt([7; 32]))
        .await
        .unwrap();
    let before = env.snapshot().to_json();
    assert_eq!(
        contract.read("increment", &json!({"by":3})).await.unwrap(),
        3
    );
    assert_eq!(before, env.snapshot().to_json());
    assert_eq!(contract.read("count", &json!({})).await.unwrap(), 0);
    let receipt = contract
        .invoke("increment", &json!({"by":3}), cfg(1))
        .await
        .unwrap();
    assert_eq!(contract.read("count", &json!({})).await.unwrap(), 3);
    assert!(receipt.response.result_xdr.fee_charged > 100);
    let copy = Snapshot::from_json(&env.snapshot().to_json())
        .unwrap()
        .restore();
    assert_eq!(env.snapshot().to_json(), copy.snapshot().to_json());
    let page = c
        .rpc()
        .request("getLedgers", json!({"startLedger":receipt.ledger}))
        .await
        .unwrap();
    let ledger = Ledger::from_json(page["ledgers"][0].clone(), Some(c.passphrase())).unwrap();
    assert_eq!(ledger.transactions().unwrap().len(), 1);
    let old = Snapshot::from_json(&before).unwrap().restore();
    let count: u32 = old
        .client()
        .contract(contract.id().unwrap().clone())
        .read_as("count", vec![])
        .await
        .unwrap();
    assert_eq!(count, 0);
}

#[tokio::test]
async fn standalone_without_network() {
    let env = network();
    exercise(&env, &env.client()).await;
}
#[tokio::test]
async fn loopback_uses_unchanged_sdk() {
    let env = StellarEnv::new();
    let server = env.serve().await.unwrap();
    let c = Client::new(server.network_config()).unwrap();
    assert_eq!(c.network().rpc_url(), Some(server.rpc_url()));
    exercise(&env, &c).await;
    server.shutdown().await;
}
