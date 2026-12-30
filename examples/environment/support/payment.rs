//! Construct a signed XLM payment without submitting it. All keys are public test fixtures.
use colibri_examples::ExampleResult;
use stellar_colibri::LocalSigner;
use stellar_colibri_testkit::env::{StellarEnv, xdr::*};

pub fn signed(env: &StellarEnv, to: &AccountId, amount: i64) -> ExampleResult<TransactionEnvelope> {
    let payer = LocalSigner::from_seed([1; 32]);
    let account = env.fund(&payer.public_key())?;
    let payment = Operation {
        source_account: None,
        body: OperationBody::Payment(PaymentOp {
            destination: to.clone().into(),
            asset: Asset::Native,
            amount,
        }),
    };
    let envelope = TransactionEnvelope::Tx(TransactionV1Envelope {
        tx: Transaction {
            source_account: payer.public_key().into(),
            seq_num: SequenceNumber(account.seq_num.0 + 1),
            fee: env.fees().base,
            operations: vec![payment].try_into()?,
            ..Default::default()
        },
        ..Default::default()
    });
    Ok(payer.sign_envelope(&envelope, &env.config().passphrase)?)
}
