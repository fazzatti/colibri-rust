use colibri_examples::{ExampleResult, funded_account};
use stellar_colibri::{
    Client, TransactionConfig, TransactionFee,
    xdr::{Operation, OperationBody, OperationType, SetOptionsOp, String32},
};
use stellar_colibri_testkit::{NetworkDetails, NetworkEnv};

fn client() -> ExampleResult<Client> {
    let json = std::env::var("COLIBRI_QUICKSTART_NETWORK")?;
    let network: NetworkDetails = serde_json::from_str(&json)?;
    assert_eq!(network.network_passphrase, NetworkEnv::Local.passphrase());
    Ok(Client::new(network)?)
}

#[tokio::test]
#[ignore = "run test-quickstart to provision the local network"]
async fn confirms_an_xlm_payment_through_colibri() -> ExampleResult {
    // Set up two test accounts on the disposable network.
    let client = client()?;
    let sender = funded_account(&client).await?;
    let receiver = funded_account(&client).await?;

    // Submit one payment and compare the RPC response with the typed receipt.
    let payment = client
        .native_xlm()
        .transfer_operation(receiver.public_key(), "25", None)?;
    let config = TransactionConfig::signed_by(&sender)
        .fee(TransactionFee::Base(100))
        .timeout(60);
    let paid = client.classic(config.operation(payment)).await?;
    assert_eq!(paid.submission.response.raw["status"], "SUCCESS");
    assert_eq!(paid.submission.response.raw["txHash"], paid.submission.hash);
    assert_eq!(paid.operations[0].operation, OperationType::Payment);
    assert!(paid.submission.ledger > 0);
    Ok(())
}

#[tokio::test]
#[ignore = "run test-quickstart to provision the local network"]
async fn reuses_the_network_for_an_independent_home_domain_update() -> ExampleResult {
    // Use a fresh account so the tests can run in either order.
    let client = client()?;
    let account = funded_account(&client).await?;

    // Publish an account setting and verify its operation type.
    let settings = Operation {
        source_account: None,
        body: OperationBody::SetOptions(SetOptionsOp {
            home_domain: Some(String32("colibri.test".try_into()?)),
            ..Default::default()
        }),
    };
    let config = TransactionConfig::signed_by(&account)
        .fee(TransactionFee::Base(100))
        .timeout(60);
    let updated = client.classic(config.operation(settings)).await?;
    assert_eq!(updated.submission.response.raw["status"], "SUCCESS");
    assert_eq!(updated.operations[0].operation, OperationType::SetOptions);
    Ok(())
}
