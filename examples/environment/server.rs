//! Pass the application's ordinary network configuration to an HTTP client.
use colibri_examples::ExampleResult;
use stellar_colibri::{
    Asset, Client, LocalSigner, NetworkConfig, TransactionConfig, TransactionFee,
    xdr::{Operation, OperationBody, PaymentOp},
};
use stellar_colibri_testkit::env::StellarEnv;

async fn pay(
    network: NetworkConfig,
    payer: &LocalSigner,
    recipient: &LocalSigner,
) -> ExampleResult<String> {
    let client = Client::new(network)?;
    let config = TransactionConfig::signed_by(payer)
        .fee(TransactionFee::Base(100))
        .timeout(60)
        .operation(Operation {
            source_account: None,
            body: OperationBody::Payment(PaymentOp {
                destination: recipient.public_key().into(),
                asset: Asset::Native,
                amount: 10_000_000,
            }),
        });
    Ok(client.classic(config).await?.submission.hash)
}

#[tokio::main]
async fn main() -> ExampleResult {
    let env = StellarEnv::new();
    let server = env.serve().await?;
    let payer = LocalSigner::generate_random();
    let recipient = LocalSigner::generate_random();
    let setup = Client::new(server.network_config())?;
    setup.fund(&payer.public_key()).await?;
    setup.fund(&recipient.public_key()).await?;
    let initial = env
        .balance(&recipient.public_key())
        .ok_or("Funding failed")?;

    // Only setup knows about the environment. The backend talks to a real loopback socket.
    let hash = pay(server.network_config(), &payer, &recipient).await?;
    assert_eq!(
        env.balance(&recipient.public_key()),
        Some(initial + 10_000_000)
    );
    println!("Confirmed payment {hash} through {}", server.rpc_url());
    server.shutdown().await;
    Ok(())
}
