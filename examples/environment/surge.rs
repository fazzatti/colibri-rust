//! Reproduce a fee auction without a live mempool.
use colibri_examples::ExampleResult;
use stellar_colibri::LocalSigner;
use stellar_colibri_testkit::env::{
    Admission, CloseMode, EnvConfig, NetworkPreset, StellarEnv, SurgeLimits, xdr::*,
};

fn bid(env: &StellarEnv, seed: u8, to: &AccountId, fee: u32) -> ExampleResult<[u8; 32]> {
    // Fixture identities only. The local signature domain stays standalone.
    let payer = LocalSigner::from_seed([seed; 32]);
    let account = env.fund(&payer.public_key())?;
    let payment = Operation {
        source_account: None,
        body: OperationBody::Payment(PaymentOp {
            destination: to.clone().into(),
            asset: Asset::Native,
            amount: 10_000_000,
        }),
    };
    let envelope = TransactionEnvelope::Tx(TransactionV1Envelope {
        tx: Transaction {
            source_account: payer.public_key().into(),
            seq_num: SequenceNumber(account.seq_num.0 + 1),
            fee,
            operations: vec![payment].try_into()?,
            ..Default::default()
        },
        ..Default::default()
    });
    let tx = payer.sign_envelope(&envelope, &env.config().passphrase)?;
    let Admission::Pending(hash) = env.submit(tx)? else {
        return Err("Bid rejected".into());
    };
    Ok(hash)
}

fn main() -> ExampleResult {
    let env = StellarEnv::with_config(EnvConfig {
        preset: Some(NetworkPreset::Mainnet),
        timestamp: 1_700_000_000,
        mode: CloseMode::Manual,
        surge: SurgeLimits {
            classic_operations: Some(2),
            ..Default::default()
        },
        ..Default::default()
    })?;
    let recipient = LocalSigner::from_seed([9; 32]).public_key();
    let before = env.fund(&recipient)?.balance;
    // The lowest bid arrives first. Admission alone does not guarantee inclusion.
    let waiting = bid(&env, 1, &recipient, 200)?;
    let highest = bid(&env, 2, &recipient, 900)?;
    let marginal = bid(&env, 3, &recipient, 500)?;
    let start = env.snapshot();
    let receipts = env.close_ledger()?;
    assert_eq!(receipts.len(), 2);
    for hash in [highest, marginal] {
        let r = env.receipt(&hash).ok_or("Missing payment")?;
        assert!(r.is_success());
        assert_eq!(r.result.fee_charged, 500);
    }
    assert!(env.receipt(&waiting).is_none());
    assert_eq!(env.balance(&recipient), Some(before + 20_000_000));
    println!("The clearing price was 500 stroops. The 200-stroop bid is still pending.");
    env.close_ledger()?;
    let last = env.receipt(&waiting).ok_or("Missing deferred payment")?;
    assert_eq!(last.result.fee_charged, 100);
    assert_eq!(env.balance(&recipient), Some(before + 30_000_000));
    println!(
        "The deferred payment cleared for {} stroops.",
        last.result.fee_charged
    );
    assert_eq!(start.restore().close_ledger()?, receipts);
    Ok(())
}
