use colibri_examples::{ExampleResult, funded_account};
use colibri_examples_stellar_quickstart::{Saved, print_links};
use stellar_colibri::{
    Client, TransactionConfig, TransactionFee,
    xdr::{Operation, OperationBody, SetOptionsOp, String32},
};
use stellar_colibri_testkit::{QuickstartOptions, StellarQuickstart};

#[tokio::main]
async fn main() -> ExampleResult {
    // Borrow the running network. This handle can query services without taking ownership.
    let settings = Saved::existing()?.options();
    let mut quickstart = StellarQuickstart::with_options(QuickstartOptions {
        use_running_ledger: true,
        ..settings
    })?;
    println!("Attaching to the local network…");
    quickstart.start().await?;
    let network = quickstart.get_network_configuration().await?;
    print_links(&network)?;

    // The same native transaction pipeline works with the discovered RPC and passphrase.
    let client = Client::new(network.network_config())?;
    let send = client.classic_pipeline();
    let sender = funded_account(&client).await?;
    let receiver = funded_account(&client).await?;
    let xlm = client.native_xlm();

    // Send 25 XLM from the envelope source.
    println!("Sending 25 XLM…");
    let pay = xlm.transfer_operation(receiver.public_key(), "25", None)?;
    let from_sender = TransactionConfig::signed_by(&sender)
        .fee(TransactionFee::Base(100))
        .timeout(30);
    let paid = send.run(from_sender.operation(pay)).await?;
    println!("First payment {}", paid.submission.hash);

    // Return 5 XLM with an explicit operation source.
    println!("Returning 5 XLM…");
    let refund =
        xlm.transfer_operation(sender.public_key(), "5", Some(receiver.public_key().into()))?;
    let from_receiver = TransactionConfig::signed_by(&receiver)
        .fee(TransactionFee::Base(100))
        .timeout(30);
    let returned = send.run(from_receiver.clone().operation(refund)).await?;
    println!("Second payment {}", returned.submission.hash);

    // Set the receiver's home domain and inspect the confirmed transactions in Lab.
    println!("Setting the home domain to colibri.test…");
    let settings = Operation {
        source_account: Some(receiver.public_key().into()),
        body: OperationBody::SetOptions(SetOptionsOp {
            home_domain: Some(String32("colibri.test".try_into()?)),
            ..Default::default()
        }),
    };
    let updated = send.run(from_receiver.operation(settings)).await?;
    println!("Settings transaction {}", updated.submission.hash);
    if let Some(url) = network.transactions_explorer_url {
        println!("Explore transactions at {url}");
    }
    Ok(())
}
