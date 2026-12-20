use colibri_examples::{ExampleResult, network};
use colibri_examples_test_recorder::recorder;
use serde_json::json;
use stellar_colibri::{
    Client, LocalSigner, TransactionConfig, TransactionFee,
    xdr::{
        CreateAccountOp, DataValue, ManageDataOp, ManageDataResult, Operation, OperationBody,
        OperationResultTr, OperationType, String64,
    },
};
use stellar_colibri_testkit::recorder::{ObservationOptions, TestObserver};

// Share the funding request. Each test still creates its own pipeline, signs
// its own transaction and waits for the previous sequence number before sending.
async fn source(client: &Client, observer: &TestObserver) -> ExampleResult<&'static LocalSigner> {
    static SENDER: tokio::sync::OnceCell<LocalSigner> = tokio::sync::OnceCell::const_new();
    SENDER
        .get_or_try_init(|| async {
            let sender = LocalSigner::generate_random();
            eprintln!("Funding a disposable classic source account…");
            observer
                .hook("Fund classic source", client.fund(&sender.public_key()))
                .await?;
            observer.log(
                "Funded classic source",
                &json!({"account":sender.public_key().to_string()}),
            );
            Ok(sender)
        })
        .await
}
static SEQUENCE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[tokio::test]
#[ignore = "funds an account and submits a test transaction"]
async fn records_creation_and_payment_in_one_envelope() -> ExampleResult {
    // Attach to an existing pipeline. The observer sees execution stages without changing its result.
    let observer = recorder()?.record_tests(file!());
    let client = Client::new(network()?)?;
    let mut send = client.classic_pipeline();
    observer.attach(
        &mut send,
        &ObservationOptions {
            network: Some(client.passphrase().into()),
            ..ObservationOptions::named("Classic transactions")
        },
    );
    let sender = source(&client, &observer).await?;

    observer.test("records_creation_and_payment_in_one_envelope",async{
        // The payment follows creation in the same envelope, so the destination already exists.
        let recipient=LocalSigner::generate_random();
        let create=Operation{
            source_account:None,
            body:OperationBody::CreateAccount(CreateAccountOp{
                destination:recipient.public_key(),
                starting_balance:20_000_000,
            })
        };
        let payment=client.native_xlm().transfer_operation(recipient.public_key(),"1",None)?;
        let config=TransactionConfig::signed_by(sender).fee(TransactionFee::Base(100)).timeout(60);

        // Capture a named call. Only publish selected fields from the raw receipt.
        let _sequence=SEQUENCE.lock().await;
        eprintln!("Creating the recipient with 2 XLM and paying it 1 XLM…");
        let result=observer.capture_opaque("Create and pay an account",send.run(config.operations([create,payment]))).await?;
        assert_eq!(result.operations.len(),2);
        assert_eq!(result.operations[0].operation,OperationType::CreateAccount);
        assert_eq!(result.operations[1].operation,OperationType::Payment);
        assert!(result.fee_charged>0);
        observer.log("Confirmed two operations",&json!({"hash":result.submission.hash,"ledger":result.submission.ledger,"feeCharged":result.fee_charged}));
        Ok(())
    }).await
}

#[tokio::test]
#[ignore = "submits an account data transaction"]
async fn records_manage_data_separately() -> ExampleResult {
    // Attach to another instance and reuse the funded source.
    let observer = recorder()?.record_tests(file!());
    let client = Client::new(network()?)?;
    let mut send = client.classic_pipeline();
    observer.attach(
        &mut send,
        &ObservationOptions::named("Classic transactions"),
    );
    let sender = source(&client, &observer).await?;

    observer
        .test("records_manage_data_separately", async {
            // ManageData adds an account entry. This call is observed directly through the pipeline.
            let data = Operation {
                source_account: None,
                body: OperationBody::ManageData(ManageDataOp {
                    data_name: String64("recorder-example".try_into()?),
                    data_value: Some(DataValue(b"testnet".as_slice().try_into()?)),
                }),
            };
            let config = TransactionConfig::signed_by(sender)
                .fee(TransactionFee::Base(100))
                .timeout(60);
            let _sequence = SEQUENCE.lock().await;
            eprintln!("Recording an account data update…");
            let result = send.run(config.operation(data)).await?;
            assert_eq!(result.operations[0].operation, OperationType::ManageData);
            assert_eq!(
                result.operations[0].result,
                OperationResultTr::ManageData(ManageDataResult::Success)
            );
            assert!(result.fee_charged > 0);
            Ok(())
        })
        .await
}
