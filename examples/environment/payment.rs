//! Pause after submission, then replay exactly the same queued payment twice.
use colibri_examples::ExampleResult;
use stellar_colibri::LocalSigner;
use stellar_colibri_testkit::env::{Admission, CloseMode, EnvConfig, Snapshot, StellarEnv, xdr::*};

fn main() -> ExampleResult {
    let env = StellarEnv::with_config(EnvConfig {
        mode: CloseMode::Manual,
        timestamp: 1_700_000_000,
        ..EnvConfig::default()
    })?;
    // These fixed seeds are public fixtures. Never fund them on a public network.
    let payer = LocalSigner::from_seed([1; 32]);
    let payee = LocalSigner::from_seed([2; 32]).public_key();
    let source = env.fund(&payer.public_key())?;
    let initial = env.fund(&payee)?.balance;
    let one_xlm = 10_000_000;
    let payment = Operation {
        source_account: None,
        body: OperationBody::Payment(PaymentOp {
            destination: payee.clone().into(),
            asset: Asset::Native,
            amount: one_xlm,
        }),
    };
    let envelope = TransactionEnvelope::Tx(TransactionV1Envelope {
        tx: Transaction {
            source_account: payer.public_key().into(),
            seq_num: SequenceNumber(source.seq_num.0 + 1),
            fee: env.fees().base,
            operations: vec![payment].try_into()?,
            ..Default::default()
        },
        ..Default::default()
    });
    let signed = payer.sign_envelope(&envelope, &env.config().passphrase)?;
    let Admission::Pending(hash) = env.submit(signed)? else {
        return Err("Expected a pending payment".into());
    };
    assert!(env.receipt(&hash).is_none());
    assert_eq!(env.balance(&payee), Some(initial));

    // Keep the checkpoint in a fresh directory. Snapshot::save refuses to overwrite.
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("pending.json");
    env.snapshot().save(&path)?;
    let replay = Snapshot::load(&path)?.restore();
    assert_eq!(replay.pending(), env.pending());

    // A different close time changes the ledger header, with the same signed transaction.
    replay.advance_time(3_600)?;
    for network in [&env, &replay] {
        network.close_ledger()?;
        let receipt = network.receipt(&hash).ok_or("Missing receipt")?;
        assert!(receipt.is_success());
        assert_eq!(network.balance(&payee), Some(initial + one_xlm));
        println!(
            "Paid 1 XLM at Unix time {} for {} stroops",
            receipt.created_at, receipt.result.fee_charged
        );
    }
    assert_eq!(
        replay.header().scp_value.close_time.0 - env.header().scp_value.close_time.0,
        3_600
    );
    Ok(())
}
