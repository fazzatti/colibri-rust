use colibri_examples::{ExampleResult, funded_account, network};
use stellar_colibri::{
    Client, Signers, TransactionBuilder, TransactionConfig,
    processes::envelope_signing_requirements,
    send_transaction, sign_envelope,
    signer::{PreAuthTransactionSigner, PreAuthorizedTransactionSigner, signatures},
    xdr::{Operation, OperationBody, SetOptionsOp, Signer},
};

#[tokio::main]
async fn main() -> ExampleResult {
    let client = Client::new(network()?)?;
    let account = funded_account(&client).await?;
    let recipient = funded_account(&client).await?;
    let source = account.public_key();

    // The install transaction consumes the next sequence. The prepared payment must use the one after it.
    let current = client.ledger_entries().account(&source).await?.seq_num.0;
    let after_install = current.checked_add(1).ok_or("Sequence overflow")?;
    let payment = client
        .native_xlm()
        .transfer_operation(recipient.public_key(), "1", None)?;
    let future = TransactionBuilder::new(source.clone())
        .operation(payment)
        .sequence(after_install)
        .timeout(120)
        .build()?;

    // The authorization commits to this exact envelope body and network, including sequence and time bounds.
    let authorization =
        PreAuthorizedTransactionSigner::from_transaction(&future, client.passphrase())?;
    let key = authorization.signer_key();
    println!("Pre-authorized transaction key {key}");

    // Install the hash with sufficient weight using the account's existing master signer.
    let settings = SetOptionsOp {
        low_threshold: Some(1),
        med_threshold: Some(1),
        high_threshold: Some(1),
        signer: Some(Signer {
            key: key.clone(),
            weight: 1,
        }),
        ..Default::default()
    };
    let install = Operation {
        source_account: None,
        body: OperationBody::SetOptions(settings),
    };
    let config = TransactionConfig::signed_by(&account)
        .sequence(current)
        .timeout(120);
    let installed = client.classic(config.operation(install)).await?;
    println!("Installed in {}", installed.submission.hash);

    // Colibri verifies the hash for this account. No decorated signature should be added.
    authorization.add_target(source.clone());
    let signers = Signers::default().with_preauthorization(authorization);
    let requirements = envelope_signing_requirements(&future);
    let authorized = sign_envelope(&future, &requirements, &signers, client.passphrase()).await?;
    println!(
        "Decorated signatures added {}",
        signatures(&authorized).len()
    );
    assert!(signatures(&authorized).is_empty());

    // Rebuilding here could change the time bounds and invalidate the hash.
    let receipt = send_transaction(
        &authorized,
        client.rpc(),
        client.passphrase(),
        Default::default(),
    )
    .await?;
    println!("Confirmed {} in ledger {}", receipt.hash, receipt.ledger);

    // Stellar removes the consumed preauthorization. Check the actual account signers after confirmation.
    let updated = client.ledger_entries().account(&source).await?;
    let removed = !updated.signers.iter().any(|signer| signer.key == key);
    println!("Signer removed automatically {removed}");
    assert!(removed);
    Ok(())
}
