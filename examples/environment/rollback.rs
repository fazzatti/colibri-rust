//! An included classic transaction can fail after paying its fee.
use colibri_examples::ExampleResult;
use stellar_colibri::LocalSigner;
use stellar_colibri_testkit::env::{StellarEnv, xdr::*};

fn main() -> ExampleResult {
    let env = StellarEnv::new();
    let payer = LocalSigner::from_seed([1; 32]);
    let payee = LocalSigner::from_seed([2; 32]).public_key();
    let missing = LocalSigner::from_seed([3; 32]).public_key();
    let source = env.fund(&payer.public_key())?;
    let before = env.fund(&payee)?.balance;
    let pay = |to: AccountId| Operation {
        source_account: None,
        body: OperationBody::Payment(PaymentOp {
            destination: to.into(),
            asset: Asset::Native,
            amount: 10_000_000,
        }),
    };
    let envelope = TransactionEnvelope::Tx(TransactionV1Envelope {
        tx: Transaction {
            source_account: payer.public_key().into(),
            seq_num: SequenceNumber(source.seq_num.0 + 1),
            fee: 2 * env.fees().base,
            operations: vec![pay(payee.clone()), pay(missing)].try_into()?,
            ..Default::default()
        },
        ..Default::default()
    });
    let signed = payer.sign_envelope(&envelope, &env.config().passphrase)?;
    let receipt = env.execute(signed)?;
    assert!(!receipt.is_success());
    let TransactionResultResult::TxFailed(results) = receipt.result.result else {
        return Err("Expected operation failure".into());
    };
    assert!(matches!(
        results[1],
        OperationResult::OpInner(OperationResultTr::Payment(PaymentResult::NoDestination))
    ));
    assert_eq!(env.balance(&payee), Some(before));

    // Read the account again. Funding an existing account preserves its state.
    let after = env.fund(&payer.public_key())?;
    assert_eq!(after.seq_num.0, source.seq_num.0 + 1);
    assert_eq!(receipt.result.fee_charged, 200);
    assert_eq!(after.balance, source.balance - receipt.result.fee_charged);
    println!("Both payments rolled back. The source paid 200 stroops and used its sequence.");
    Ok(())
}
