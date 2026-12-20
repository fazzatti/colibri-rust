use colibri_examples::{ExampleResult, funded_account, network};
use futures::future::join_all;
use stellar_colibri::{
    Client, NativeAccount, TransactionConfig, plugins::ChannelAccountsPlugin, transaction,
};

#[tokio::main]
async fn main() -> ExampleResult {
    // Two channel accounts give four transactions two independent sources of sequence numbers.
    let client = Client::new(network()?)?;
    let sender = funded_account(&client).await?;
    let recipient = funded_account(&client).await?;
    let sponsor = NativeAccount::from(sender.clone());
    let config = TransactionConfig::signed_by(&sender).timeout(120);
    let accounts = client.channel_accounts();
    println!("Opening two channels…");
    let channels = accounts.open(&sponsor, 2, false, config.clone()).await?;

    // Keep the result until cleanup. Even a failed funding transaction should lead to a close attempt.
    let payments: ExampleResult = async {
        // Each channel will pay its own fees. Fund both using one classic transaction.
        let xlm = client.native_xlm();
        let fund_first = xlm.transfer_operation(channels[0].address().clone(), "1", None)?;
        let fund_second = xlm.transfer_operation(channels[1].address().clone(), "1", None)?;
        client
            .classic(config.clone().operations([fund_first, fund_second]))
            .await?;

        // Share one plugin across the four concurrent calls. The sender remains the payment operation source.
        let pool = ChannelAccountsPlugin::new(channels.clone());
        let payments = xlm.with_plugin(pool);
        let requests = (0..4).map(|_| {
            let send = config.clone().operation_source(sender.public_key());
            payments.transfer(recipient.public_key(), "1", send)
        });

        // Wait for every request before reclaiming the channels, including when one fails.
        println!("Submitting four payments over two channels…");
        for result in join_all(requests).await {
            let receipt = result?;
            let envelope = &receipt.submission.response.envelope_xdr;
            println!(
                "Channel {} confirmed {}",
                transaction::source(envelope),
                receipt.submission.hash
            );
        }
        Ok(())
    }
    .await;

    // Closing merges remaining balances into the sponsor and releases the sponsored reserves.
    println!("Closing both channels…");
    let cleanup = accounts.close(&sponsor, &channels, config).await;
    payments?;
    cleanup?;
    Ok(())
}
