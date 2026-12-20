use colibri_examples::{ExampleResult, network};
use colibri_examples_test_recorder::recorder;
use serde_json::json;
use stellar_colibri::{Client, LocalSigner, TransactionConfig, TransactionFee};
use stellar_colibri_testkit::recorder::{ObservationOptions, TestObserver};

// Fund the two disposable accounts only once for this test binary. The local
// standalone network may also need its native asset contract deployed.
async fn accounts(
    client: &Client,
    observer: &TestObserver,
) -> ExampleResult<&'static (LocalSigner, LocalSigner)> {
    static USERS: tokio::sync::OnceCell<(LocalSigner, LocalSigner)> =
        tokio::sync::OnceCell::const_new();
    USERS.get_or_try_init(||async{
        let sender=LocalSigner::generate_random();
        let recipient=LocalSigner::generate_random();
        eprintln!("Funding two disposable contract accounts…");
        observer.capture("Fund sender",client.fund(&sender.public_key())).await?;
        observer.capture("Fund recipient",client.fund(&recipient.public_key())).await?;
        observer.log("Funded token accounts",&json!({"sender":sender.public_key().to_string(),"recipient":recipient.public_key().to_string()}));
        if std::env::var_os("COLIBRI_QUICKSTART_NETWORK").is_some(){
            client.native_xlm().to_contract()?.deploy(TransactionConfig::signed_by(&sender)).await?;
        }
        Ok((sender,recipient))
    }).await
}

#[tokio::test]
#[ignore = "funds accounts and simulates balance calls"]
async fn records_three_independent_balance_simulations() -> ExampleResult {
    // Have the observer create the XLM client and watch both of its pipelines.
    let observer = recorder()?.record_tests(file!());
    let client = Client::new(network()?)?;
    let (_, recipient) = accounts(&client, &observer).await?;
    let xlm = observer.create(&ObservationOptions::named("XLM contract"), || {
        client.native_xlm().to_contract()
    })?;

    observer
        .test("records_three_independent_balance_simulations", async {
            // Collect three samples of the same call. Each read simulates without submitting.
            let address = recipient.address();
            eprintln!("Sampling three XLM balance simulations…");
            let first = observer
                .capture_with(
                    &ObservationOptions {
                        metadata: Some(json!({"sample":1})),
                        ..ObservationOptions::named("Read recipient balance")
                    },
                    xlm.balance(&address),
                )
                .await?;
            assert!(first > 0);

            let second = observer
                .capture_with(
                    &ObservationOptions {
                        metadata: Some(json!({"sample":2})),
                        ..ObservationOptions::named("Read recipient balance")
                    },
                    xlm.balance(&address),
                )
                .await?;
            assert!(second > 0);

            let third = observer
                .capture_with(
                    &ObservationOptions {
                        metadata: Some(json!({"sample":3})),
                        ..ObservationOptions::named("Read recipient balance")
                    },
                    xlm.balance(&address),
                )
                .await?;
            assert!(third > 0);
            Ok(())
        })
        .await
}

#[tokio::test]
#[ignore = "transfers test funds through the native asset contract"]
async fn records_a_confirmed_transfer_and_checks_the_balance_delta() -> ExampleResult {
    let observer = recorder()?.record_tests(file!());
    let client = Client::new(network()?)?;
    let (sender, recipient) = accounts(&client, &observer).await?;
    let xlm = observer.create(&ObservationOptions::named("XLM contract"), || {
        client.native_xlm().to_contract()
    })?;

    observer
        .test(
            "records_a_confirmed_transfer_and_checks_the_balance_delta",
            async {
                // Compare the recipient's two reads with the confirmed transfer in between.
                let before = xlm.balance(&recipient.address()).await?;
                let amount = 10_000_000;
                let config = TransactionConfig::signed_by(sender)
                    .fee(TransactionFee::Base(100_000))
                    .timeout(60);
                eprintln!("Sending 1 XLM through the native asset contract…");
                let transfer = observer
                    .capture_opaque(
                        "Transfer 1 XLM",
                        xlm.transfer(&sender.address(), &recipient.address(), amount, config),
                    )
                    .await?;
                let after = xlm.balance(&recipient.address()).await?;
                assert_eq!(after - before, amount);
                observer.log(
                    "Confirmed SAC transfer",
                    &json!({"hash":transfer.hash,"amount":amount}),
                );
                Ok(())
            },
        )
        .await
}
