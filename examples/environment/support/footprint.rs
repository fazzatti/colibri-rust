//! Prepare, sign and execute a single TTL operation against the selected footprint.
use colibri_examples::ExampleResult;
use stellar_colibri::{LocalSigner, ledger::keys};
use stellar_colibri_testkit::env::{Receipt, StellarEnv, xdr::*};

pub fn submit(
    env: &StellarEnv,
    body: OperationBody,
    footprint: LedgerFootprint,
) -> ExampleResult<Receipt> {
    let payer = LocalSigner::from_seed([1; 32]);
    let source = env.fund(&payer.public_key())?;
    let mut tx = Transaction {
        source_account: payer.public_key().into(),
        seq_num: SequenceNumber(source.seq_num.0 + 1),
        fee: env.fees().base,
        operations: vec![Operation {
            source_account: None,
            body,
        }]
        .try_into()?,
        ext: TransactionExt::V1(SorobanTransactionData {
            resources: SorobanResources {
                footprint,
                ..Default::default()
            },
            ..Default::default()
        }),
        ..Default::default()
    };
    let unsigned = |tx| {
        TransactionEnvelope::Tx(TransactionV1Envelope {
            tx,
            ..Default::default()
        })
    };

    // The simulation estimates rent and resource limits. It does not renew the entry.
    let preview = env.simulate(&unsigned(tx.clone()))?;
    if let Some(error) = preview.get("error") {
        return Err(format!("TTL simulation failed with {error}").into());
    }
    let encoded = preview["transactionData"]
        .as_str()
        .ok_or("Missing transaction data")?;
    let data = SorobanTransactionData::from_xdr_base64(encoded, Limits::none())?;
    let resource_fee = u32::try_from(data.resource_fee)?;
    tx.fee = tx.fee.checked_add(resource_fee).ok_or("Fee exceeds u32")?;
    tx.ext = TransactionExt::V1(data);
    let signed = payer.sign_envelope(&unsigned(tx), &env.config().passphrase)?;
    let receipt = env.execute(signed)?;
    if !receipt.is_success() {
        return Err(format!("TTL operation failed with {:?}", receipt.result).into());
    }
    Ok(receipt)
}

pub fn last_live(env: &StellarEnv, key: &LedgerKey) -> ExampleResult<u32> {
    let entry = env
        .entry(&LedgerKey::Ttl(keys::ttl(key)?))
        .ok_or("Missing TTL")?;
    let LedgerEntryData::Ttl(ttl) = entry.data else {
        return Err("Expected a TTL entry".into());
    };
    Ok(ttl.live_until_ledger_seq)
}
