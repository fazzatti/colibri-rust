use colibri_examples::{ExampleResult, funded_account, network};
use stellar_colibri::{
    Client, TransactionConfig,
    error::codes::PLG_SEP29_004,
    plugins::{SEP29_MEMO_REQUIRED_DATA_NAME, Sep29Plugin},
    xdr::{DataValue, ManageDataOp, Operation, OperationBody, String64},
};

#[tokio::main]
async fn main() -> ExampleResult {
    let client = Client::new(network()?)?;
    let sender = funded_account(&client).await?;
    let recipient = funded_account(&client).await?;

    // The recipient signals its SEP-29 preference by storing the byte "1" in config.memo_required.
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

    // The sender opts into the check. This payment deliberately omits its memo.
    let xlm = client.native_xlm().with_plugin(Sep29Plugin);
    let send = TransactionConfig::signed_by(&sender).timeout(60);
    let error = match xlm.transfer(recipient.public_key(), "1", send).await {
        Err(error) if error.is(PLG_SEP29_004) => error,
        Err(other) => return Err(other.into()),
        Ok(_) => return Err("Expected SEP-29 to prevent submission".into()),
    };

    // The plugin stops before submission. Only the recipient can supply the correct memo.
    println!("Payment blocked by {}", error.code);
    println!("{}", error.details.as_deref().unwrap_or(&error.message));
    Ok(())
}
