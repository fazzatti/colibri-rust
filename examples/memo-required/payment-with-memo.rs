use colibri_examples::{ExampleResult, funded_account, network};
use stellar_colibri::{
    Client, TransactionConfig,
    plugins::{SEP29_MEMO_REQUIRED_DATA_NAME, Sep29Plugin},
    xdr::{DataValue, ManageDataOp, Memo, Operation, OperationBody, String64},
};

#[tokio::main]
async fn main() -> ExampleResult {
    let client = Client::new(network()?)?;
    let sender = funded_account(&client).await?;
    let recipient = funded_account(&client).await?;

    // Store the SEP-29 preference on the receiving account.
    let setting = ManageDataOp {
        data_name: String64(SEP29_MEMO_REQUIRED_DATA_NAME.try_into()?),
        data_value: Some(DataValue(b"1".as_slice().try_into()?)),
    };
    let update = Operation {
        source_account: None,
        body: OperationBody::ManageData(setting),
    };
    let opt_in = TransactionConfig::signed_by(&recipient).timeout(60);
    println!("Enabling the recipient's memo requirement…");
    client.classic(opt_in.operation(update)).await?;

    // Suppose the recipient assigned ID 12345 to the deposit. SEP-29 checks presence only.
    let xlm = client.native_xlm().with_plugin(Sep29Plugin);
    let send = TransactionConfig::signed_by(&sender)
        .timeout(60)
        .memo(Memo::Id(12345));
    let receipt = xlm.transfer(recipient.public_key(), "1", send).await?;
    println!(
        "Confirmed payment with memo ID 12345 in {}",
        receipt.submission.hash
    );
    Ok(())
}
