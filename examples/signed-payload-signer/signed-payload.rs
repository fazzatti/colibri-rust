use colibri_examples::{ExampleResult, funded_account, network};
use stellar_colibri::{
    Client, EnvelopeSigner, Signers, TransactionBuilder, TransactionConfig, send_transaction,
    signer::{
        Ed25519SignedPayloadSigner, append_signature, hint, signatures, transaction_hash,
        verify_signature,
    },
    xdr::DecoratedSignature,
};

#[tokio::main]
async fn main() -> ExampleResult {
    let client = Client::new(network()?)?;
    let alice = funded_account(&client).await?;
    let bob = funded_account(&client).await?;
    let bob_id = bob.public_key();

    // Bob prepares transaction C, a two-XLM payment to Alice. Its sequence and timeout are now fixed.
    let payment = client
        .native_xlm()
        .transfer_operation(alice.public_key(), "2", None)?;
    let builder = TransactionBuilder::new(bob_id.clone())
        .operation(payment)
        .timeout(300);
    let transaction_c = client.build(&builder).await?;

    // Bob explicitly consents to disclosing a signature over C as a signed-payload requirement of D.
    let disclosure =
        Ed25519SignedPayloadSigner::for_transaction(bob, &transaction_c, client.passphrase())?;
    let payload_key = disclosure.signer_key();
    println!("Public signed-payload key {payload_key}");

    // Alice signs D, a one-XLM payment to Bob. Its additional precondition requires Bob's signature over C.
    let signers = Signers::from(alice.clone()).with_envelope(disclosure);
    let config = TransactionConfig::new(alice.public_key())
        .extra_signer(payload_key)
        .with_signers(signers)
        .timeout(120);
    let receipt_d = client
        .native_xlm()
        .transfer(bob_id.clone(), "1", config)
        .await?;
    println!("D confirmed {}", receipt_d.submission.hash);

    // Verify the disclosed signature against the original network-bound digest before using it.
    let confirmed_d = &receipt_d.submission.response.envelope_xdr;
    let digest = transaction_hash(&transaction_c, client.passphrase())?;
    let disclosed = signatures(confirmed_d)
        .iter()
        .find(|item| verify_signature(&bob_id, &digest, item.signature.0.as_slice()))
        .ok_or("The confirmed payment did not disclose Bob's signature over C")?;

    // C requires Bob's ordinary Ed25519 hint. Preserve the verified signature bytes exactly.
    let signature = DecoratedSignature {
        hint: hint(&bob_id),
        signature: disclosed.signature.clone(),
    };
    let signed_c = append_signature(&transaction_c, signature)?;
    let receipt_c = send_transaction(
        &signed_c,
        client.rpc(),
        client.passphrase(),
        Default::default(),
    )
    .await?;
    println!(
        "C confirmed with Bob's disclosed signature {}",
        receipt_c.hash
    );
    Ok(())
}
