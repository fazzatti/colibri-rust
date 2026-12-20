use super::*;
use serde_json::{Value, json};
use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};
use stellar_colibri::{
    Contract, DeployOptions, RpcClient, Signers, async_trait, rpc::RpcTransport,
    signer::DelegatedSigner,
};
const ASSET: &[u8] = include_bytes!(
    "../../../verification/fixtures/contracts/delegated_asset_account_contract.wasm"
);
const RECURSIVE: &[u8] = include_bytes!(
    "../../../verification/fixtures/contracts/recursive_delegate_account_contract.wasm"
);

#[derive(Clone)]
struct Counter(RpcClient, Arc<AtomicU32>);
#[async_trait]
impl RpcTransport for Counter {
    async fn request(&self, method: &str, params: Value) -> stellar_colibri::Result<Value> {
        if method == "simulateTransaction" {
            self.1.fetch_add(1, Ordering::Relaxed);
        }
        self.0.request(method, params).await
    }
}
struct Setup {
    c: Client,
    admin: LocalSigner,
    recipient: LocalSigner,
    token: StellarAssetContract,
    calls: Arc<AtomicU32>,
}
type SetupResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;
impl Setup {
    async fn new() -> SetupResult<Self> {
        let c = client();
        let calls = Arc::new(AtomicU32::new(0));
        let rpc = RpcClient::with_transport(Counter(c.rpc().clone(), calls.clone()));
        let c = Client::with_clients(c.network().clone(), rpc, c.http().clone());
        let token = native(&c).await?;
        let admin = funded(&c).await?;
        let recipient = funded(&c).await?;
        Ok(Self {
            c,
            admin,
            recipient,
            token,
            calls,
        })
    }
    fn simulations(&self) -> u32 {
        self.calls.swap(0, Ordering::Relaxed)
    }
    async fn node(&self, bytes: &[u8], children: &[&DelegatedSigner]) -> SetupResult<Contract> {
        let addresses = children
            .iter()
            .map(|v| v.address().to_string())
            .collect::<Vec<_>>();
        let options = DeployOptions::default().constructor(json!({"nested_delegates":addresses}));
        Ok(deploy(&self.c, &self.admin, bytes, options).await?)
    }
    async fn recursive(&self, children: Vec<DelegatedSigner>) -> SetupResult<DelegatedSigner> {
        let contract = self
            .node(RECURSIVE, &children.iter().collect::<Vec<_>>())
            .await?;
        Ok(
            DelegatedSigner::new(ScAddress::Contract(contract.id()?.clone()))
                .with_delegates(children)?,
        )
    }
    async fn top(&self, children: &[&DelegatedSigner]) -> SetupResult<Contract> {
        let contract = self.node(ASSET, children).await?;
        let to = ScAddress::Contract(contract.id()?.clone());
        self.simulations();
        self.token
            .transfer(
                &self.admin.address(),
                &to,
                100_000_000,
                TransactionConfig::signed_by(&self.admin),
            )
            .await?;
        assert_eq!(self.simulations(), 1);
        Ok(contract)
    }
    fn args(&self) -> Value {
        json!({"token":self.token.id().to_string(),"to":self.recipient.address().to_string(),"amount":"10000000"})
    }
    fn config(
        &self,
        target: &Contract,
        nested: Vec<DelegatedSigner>,
    ) -> SetupResult<TransactionConfig> {
        let address = ScAddress::Contract(target.id()?.clone());
        let signer = DelegatedSigner::new(address).with_delegates(nested)?;
        let config = TransactionConfig::new(self.admin.public_key())
            .fee(TransactionFee::Inclusion(10_000_000))
            .with_signers(Signers::from(self.admin.clone()).with_auth(signer));
        Ok(config)
    }
}
async fn leaf(c: &Client) -> SetupResult<DelegatedSigner> {
    let key = funded(c).await?;
    Ok(DelegatedSigner::new(key.address()).with_signer(key))
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn direct() -> TestResult {
    let s = Setup::new().await?;
    let key = leaf(&s.c).await?;
    let top = s.top(&[&key]).await?;
    let account = ScAddress::Contract(top.id()?.clone());
    let before = s.token.balance(&account).await?;
    s.simulations();
    let withdrawal = top
        .invoke("withdraw", &s.args(), s.config(&top, vec![key])?)
        .await?;
    assert_eq!(s.simulations(), 2);
    assert_eq!(withdrawal.hash.len(), 64);
    assert_eq!(s.token.balance(&account).await?, before - 10_000_000);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn single_recursive_node() -> TestResult {
    let s = Setup::new().await?;
    let node = s.recursive(vec![leaf(&s.c).await?]).await?;
    let top = s.top(&[&node]).await?;
    let account = ScAddress::Contract(top.id()?.clone());
    let before = s.token.balance(&account).await?;
    s.simulations();
    let result = top
        .invoke("withdraw", &s.args(), s.config(&top, vec![node])?)
        .await?;
    assert_eq!(s.simulations(), 2);
    assert_eq!(result.hash.len(), 64);
    assert_eq!(s.token.balance(&account).await?, before - 10_000_000);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn deep_chain() -> TestResult {
    let s = Setup::new().await?;
    let inner = s.recursive(vec![leaf(&s.c).await?]).await?;
    let outer = s.recursive(vec![inner]).await?;
    let top = s.top(&[&outer]).await?;
    let account = ScAddress::Contract(top.id()?.clone());
    let before = s.token.balance(&account).await?;
    s.simulations();
    let result = top
        .invoke("withdraw", &s.args(), s.config(&top, vec![outer])?)
        .await?;
    assert_eq!(s.simulations(), 2);
    assert_eq!(result.hash.len(), 64);
    assert_eq!(s.token.balance(&account).await?, before - 10_000_000);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn sibling_delegates() -> TestResult {
    let s = Setup::new().await?;
    let parent = s
        .recursive(vec![leaf(&s.c).await?, leaf(&s.c).await?])
        .await?;
    let top = s.top(&[&parent]).await?;
    let account = ScAddress::Contract(top.id()?.clone());
    let before = s.token.balance(&account).await?;
    s.simulations();
    let result = top
        .invoke("withdraw", &s.args(), s.config(&top, vec![parent])?)
        .await?;
    assert_eq!(s.simulations(), 2);
    assert_eq!(result.hash.len(), 64);
    assert_eq!(s.token.balance(&account).await?, before - 10_000_000);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn separate_branches() -> TestResult {
    let s = Setup::new().await?;
    let a = s.recursive(vec![leaf(&s.c).await?]).await?;
    let b = s.recursive(vec![leaf(&s.c).await?]).await?;
    let top = s.top(&[&a, &b]).await?;
    let account = ScAddress::Contract(top.id()?.clone());
    let before = s.token.balance(&account).await?;
    s.simulations();
    let result = top
        .invoke("withdraw", &s.args(), s.config(&top, vec![b, a])?)
        .await?;
    assert_eq!(s.simulations(), 2);
    assert_eq!(result.hash.len(), 64);
    assert_eq!(s.token.balance(&account).await?, before - 10_000_000);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn direct_siblings() -> TestResult {
    let s = Setup::new().await?;
    let a = leaf(&s.c).await?;
    let b = leaf(&s.c).await?;
    let top = s.top(&[&a, &b]).await?;
    let account = ScAddress::Contract(top.id()?.clone());
    let before = s.token.balance(&account).await?;
    s.simulations();
    let result = top
        .invoke("withdraw", &s.args(), s.config(&top, vec![b, a])?)
        .await?;
    assert_eq!(s.simulations(), 2);
    assert_eq!(result.hash.len(), 64);
    assert_eq!(s.token.balance(&account).await?, before - 10_000_000);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn missing_delegate_signature() -> TestResult {
    let s = Setup::new().await?;
    let delegate = leaf(&s.c).await?;
    let top = s.top(&[&delegate]).await?;
    let unsigned = DelegatedSigner::new(delegate.address().clone());
    let err = top
        .invoke("withdraw", &s.args(), s.config(&top, vec![unsigned])?)
        .await
        .unwrap_err();
    assert_eq!(s.simulations(), 2);
    assert!(err.is(SIM_001) || err.is(SIM_004), "{err:?}");
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn unexpected_delegate() -> TestResult {
    let s = Setup::new().await?;
    let actual = leaf(&s.c).await?;
    let other = leaf(&s.c).await?;
    let top = s.top(&[&actual]).await?;
    let err = top
        .invoke("withdraw", &s.args(), s.config(&top, vec![other])?)
        .await
        .unwrap_err();
    assert_eq!(s.simulations(), 2);
    assert!(err.is(SIM_001) || err.is(SIM_004), "{err:?}");
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn incorrect_signer() -> TestResult {
    let s = Setup::new().await?;
    let delegate = leaf(&s.c).await?;
    let top = s.top(&[&delegate]).await?;
    let wrong = DelegatedSigner::new(delegate.address().clone())
        .with_signer(LocalSigner::generate_random());
    let err = top
        .invoke("withdraw", &s.args(), s.config(&top, vec![wrong])?)
        .await
        .unwrap_err();
    assert_eq!(s.simulations(), 2);
    assert!(err.is(SIM_001) || err.is(SIM_004), "{err:?}");
    Ok(())
}
