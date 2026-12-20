use colibri_examples::{ExampleResult, funded_account, network};
use futures::future::join_all;
use stellar_colibri::{
    Client, NativeAccount, TransactionConfig, TransactionFee,
    plugins::{ChannelAccountsPlugin, FeeBumpPlugin},
};

#[tokio::main]
async fn main() -> ExampleResult {
    // One sponsor covers fees. A separate sender transfers XLM to 30 muxed IDs on its own base account.
    let client = Client::new(network()?)?;
    let payer = funded_account(&client).await?;
    let actor = funded_account(&client).await?;
    let sponsor = NativeAccount::from(payer.clone());
    let sender = NativeAccount::from(actor.clone());
    let sponsor_config = TransactionConfig::signed_by(&payer)
        .fee(TransactionFee::Base(100_000))
        .timeout(30);
    let send = TransactionConfig::signed_by(&actor)
        .fee(TransactionFee::Base(100_000))
        .timeout(30);
    let mut xlm = client.native_xlm().to_contract()?;
    xlm.deploy(sponsor_config.clone()).await?;
    println!("Base account {}", sender.address());
    println!("First muxed destination {}", sender.muxed_address(1));

    // Five independent sequence numbers allow up to five submissions at once.
    let accounts = client.channel_accounts();
    println!("Opening five channels…");
    let channels = accounts
        .open(&sponsor, 5, false, sponsor_config.clone())
        .await?;

    // Attach the sequence allocator first. The fee-bump plugin then wraps each signed inner transaction.
    let pipeline = xlm.invoke_pipe();
    *pipeline = pipeline
        .with_plugin(ChannelAccountsPlugin::new(channels.clone()))
        .with_plugin(FeeBumpPlugin::signed_by(&payer, 10_000_000));

    // The token call uses Soroban's muxed-address XDR. The ID distinguishes destinations sharing the same balance.
    println!("Submitting 30 sponsored transfers…");
    let requests = (1..=30).map(|id| {
        let to = sender.muxed_sc_address(id);
        let from = actor.address();
        let token = &xlm;
        let config = send.clone();
        async move {
            let receipt = token.transfer(&from, &to, 10_000_000, config).await?;
            println!("Receiver {id} at {to} confirmed {}", receipt.hash);
            Ok::<_, stellar_colibri::ColibriError>(receipt.hash)
        }
    });
    let results = join_all(requests).await;

    // Settle every call before closing, including when a submission fails.
    println!("Closing the five channels…");
    accounts.close(&sponsor, &channels, sponsor_config).await?;
    let mut failures = 0;
    for (index, result) in results.into_iter().enumerate() {
        if let Err(error) = result {
            failures += 1;
            eprintln!("Receiver {} failed with {error}", index + 1);
        }
    }
    if failures > 0 {
        return Err(format!("{failures} transfers failed").into());
    }
    println!("Confirmed all 30 transfers");
    Ok(())
}
