use colibri::{
    Client, ContractId, NetworkConfig, Result, RpcClient, async_trait,
    http::HttpClient,
    rpc::RpcTransport,
    wire,
    xdr::{AccountId, ScAddress, ScVal, SorobanTransactionData},
};
use serde_json::{Value, json};

struct Captured;
#[async_trait]
impl RpcTransport for Captured {
    async fn request(&self, method: &str, params: Value) -> Result<Value> {
        assert_eq!(method, "simulateTransaction");
        assert!(params["transaction"].is_string());
        let data = SorobanTransactionData {
            resource_fee: 400,
            ..Default::default()
        };
        Ok(
            json!({"latestLedger":30,"minResourceFee":"400","transactionData":wire::base64(&data)?,
            "results":[{"auth":[],"xdr":wire::base64(&ScVal::from(123_i128))?}]}),
        )
    }
}
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let client = Client::with_clients(
        NetworkConfig::testnet(),
        RpcClient::with_transport(Captured),
        HttpClient::new()?,
    );
    let token = client.token(ContractId::default());
    let balance = token
        .balance(&ScAddress::Account(AccountId::default()))
        .await?;
    assert_eq!(balance, 123);
    println!("Read {balance} units from a simulated SEP-41 balance call");
    Ok(())
}
