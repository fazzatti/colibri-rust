use colibri_examples::{ExampleResult, funded_account, network};
use stellar_colibri::{
    Client, EnvelopeSigner, Signers, TransactionConfig,
    signer::{HashXSigner, signatures},
};

#[tokio::main]
async fn main() -> ExampleResult {
    let client = Client::new(network()?)?;
    let sender = funded_account(&client).await?;
    let recipient = funded_account(&client).await?;

    // Hash-X commits to a random preimage. It becomes public in the submitted envelope. Never reuse it.
    let hash_x = HashXSigner::generate_random()?;
    let key = hash_x.signer_key();
    println!("Public Hash-X identity {key}");

    // Extra signers are transaction preconditions. Both the source signature and the preimage are required.
    let signers = Signers::from(sender.clone()).with_envelope(hash_x);
    let config = TransactionConfig::new(sender.public_key())
        .extra_signer(key)
        .with_signers(signers)
        .timeout(120);
    println!("Submitting the payment with both authorizations…");
    let receipt = client
        .native_xlm()
        .transfer(recipient.public_key(), "1", config)
        .await?;

    // Inspect the count without logging the revealed bytes.
    let envelope = &receipt.submission.response.envelope_xdr;
    println!("Confirmed payment {}", receipt.submission.hash);
    println!("Decorated signatures {}", signatures(envelope).len());
    assert_eq!(signatures(envelope).len(), 2);
    Ok(())
}
