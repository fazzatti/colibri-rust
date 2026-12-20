use super::*;
use serde_json::{Value, json};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use stellar_colibri::{
    Contract, ContractSource, RpcClient, async_trait, hash,
    rpc::{HttpRpc, RpcTransport},
};
const VERSION_ONE: &[u8] =
    include_bytes!("../../../verification/fixtures/build/upgradeable-v1.wasm");
const VERSION_TWO: &[u8] =
    include_bytes!("../../../verification/fixtures/build/upgradeable-v2.wasm");
const MANAGER: &[u8] =
    include_bytes!("../../../verification/fixtures/contracts/executable_ref_manager_contract.wasm");

// Disconnect this client's RPC without disrupting parallel network tests.
struct Switch {
    disconnected: Arc<AtomicBool>,
    live: RpcClient,
    closed: HttpRpc,
}
#[async_trait]
impl RpcTransport for Switch {
    async fn request(&self, method: &str, params: Value) -> stellar_colibri::Result<Value> {
        if self.disconnected.load(Ordering::SeqCst) {
            self.closed.request(method, params).await
        } else {
            self.live.request(method, params).await
        }
    }
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn refresh_is_explicit_and_atomic() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let config = TransactionConfig::signed_by(&user).timeout(120);
    let mut v1 = c.wasm(VERSION_ONE);
    assert!(v1.loaded_snapshot().is_none());
    v1.upload_wasm(config.clone()).await?;
    let mut v2 = c.wasm(VERSION_TWO);
    v2.upload_wasm(config.clone()).await?;
    let mut by_hash = Contract::new(c.clone(), ContractSource::WasmHash(Hash(hash(VERSION_ONE))));
    by_hash.load_spec_from_network().await?;
    let observation = by_hash.loaded_snapshot().unwrap();
    assert!(observation.observed_at_ledger > 0);
    assert!(observation.reference.is_none());
    assert_eq!(
        observation.executable,
        ContractExecutable::Wasm(v1.wasm_hash()?.clone())
    );
    let manager = deploy(&c, &user, MANAGER, Default::default()).await?;
    manager
        .invoke(
            "set",
            &json!({"tag":"stable","wasm_hash":hash(VERSION_ONE)}),
            config.clone(),
        )
        .await?;
    let disconnected = Arc::new(AtomicBool::new(false));
    let rpc = RpcClient::with_transport(Switch {
        live: c.rpc().clone(),
        disconnected: disconnected.clone(),
        closed: HttpRpc::new("http://127.0.0.1:0/rpc".parse()?, c.http().clone()),
    });
    let local = Client::with_clients(c.network().clone(), rpc, c.http().clone());
    let reference = keys::external_reference(&manager.id()?.to_string(), b"stable")?;
    let mut pinned = Contract::new(local, ContractSource::ExternalRef(reference));
    pinned.load_spec_from_network().await?;
    let first = pinned.loaded_snapshot().unwrap().clone();
    assert!(first.reference.is_some());
    assert_eq!(first.wasm_hash, *v1.wasm_hash()?);
    assert_eq!(pinned.wasm()?, VERSION_ONE);
    pinned.deploy(config.clone(), Default::default()).await?;
    let mut by_id = c.contract(pinned.id()?.clone());
    by_id.load_spec_from_network().await?;
    let observed = by_id.loaded_snapshot().unwrap();
    assert_eq!(observed.contract_id.as_ref(), Some(pinned.id()?));
    assert!(observed.reference.is_some());
    assert!(observed.instance.is_some());
    manager
        .invoke(
            "set",
            &json!({"tag":"stable","wasm_hash":hash(VERSION_TWO)}),
            config,
        )
        .await?;
    assert_eq!(pinned.loaded_snapshot(), Some(&first));
    assert_eq!(&pinned.code().await?.hash, v2.wasm_hash()?);
    assert_eq!(pinned.loaded_snapshot(), Some(&first));
    assert_eq!(pinned.wasm_hash()?, v1.wasm_hash()?);
    pinned.load_spec_from_network().await?;
    let second = pinned.loaded_snapshot().unwrap().clone();
    assert!(second.observed_at_ledger > first.observed_at_ledger);
    assert_eq!(&second.wasm_hash, v2.wasm_hash()?);
    assert_eq!(pinned.wasm()?, VERSION_TWO);
    assert_eq!(pinned.read("version", &json!({})).await?, json!(2));
    let prior = pinned.wasm()?.as_ptr();
    let spec = pinned.spec()?.clone();
    disconnected.store(true, Ordering::SeqCst);
    assert!(pinned.load_spec_from_network().await.is_err());
    assert_eq!(pinned.loaded_snapshot(), Some(&second));
    assert_eq!(pinned.wasm_hash()?, v2.wasm_hash()?);
    assert_eq!(pinned.wasm()?.as_ptr(), prior);
    assert_eq!(pinned.spec()?, &spec);
    Ok(())
}
