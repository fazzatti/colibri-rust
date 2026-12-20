use colibri_examples::{ExampleResult, funded_account, network};
use stellar_colibri::{
    Client, TransactionConfig, TransactionFee, plugins::FeeBumpPlugin, transaction,
    xdr::TransactionEnvelope,
};

#[tokio::main]
async fn main() -> ExampleResult {
    // The sponsor needs its own signing key and XLM to pay for the sender's transaction.
    let client = Client::new(network()?)?;
    let sender = funded_account(&client).await?;
    let recipient = funded_account(&client).await?;
    let sponsor = funded_account(&client).await?;

    // The plugin wraps the signed payment immediately before submission and signs the outer envelope.
    let sponsorship = FeeBumpPlugin::signed_by(&sponsor, 1_000);
    let xlm = client.native_xlm().with_plugin(sponsorship);
    let config = TransactionConfig::signed_by(&sender)
        .fee(TransactionFee::Base(100))
        .timeout(60);
    println!("Sending a sponsored XLM payment…");
    let receipt = xlm.transfer(recipient.public_key(), "1", config).await?;

    // Inspect both envelopes to see whose sequence advanced and whose balance paid the fee.
    let envelope = &receipt.submission.response.envelope_xdr;
    let TransactionEnvelope::TxFeeBump(outer) = envelope else {
        return Err("Expected a confirmed fee-bump envelope".into());
    };
    let payment = &transaction::inner(outer).tx;
    println!("Payment source {}", payment.source_account);
    println!("Fee payer {}", outer.tx.fee_source);
    println!("Outer fee bid {} stroops", outer.tx.fee);
    println!("Actual fee charged {} stroops", receipt.fee_charged);
    println!("Confirmed transaction {}", receipt.submission.hash);
    assert_eq!(outer.tx.fee_source, sponsor.public_key().into());
    assert_eq!(payment.source_account, sender.public_key().into());
    Ok(())
}
