//! Preflight a real Wasm upload without submitting it.
use colibri_examples::ExampleResult;
use stellar_colibri::LocalSigner;
use stellar_colibri_testkit::env::{StellarEnv, xdr::*};

const WASM: &[u8] = include_bytes!("../contract/contract/counter.wasm");

fn main() -> ExampleResult {
    let env = StellarEnv::new();
    let owner = LocalSigner::from_seed([1; 32]).public_key();
    let source = env.fund(&owner)?;
    let upload = Operation {
        source_account: None,
        body: OperationBody::InvokeHostFunction(InvokeHostFunctionOp {
            host_function: HostFunction::UploadContractWasm(WASM.to_vec().try_into()?),
            auth: Default::default(),
        }),
    };
    let draft = TransactionEnvelope::Tx(TransactionV1Envelope {
        tx: Transaction {
            source_account: owner.into(),
            seq_num: SequenceNumber(source.seq_num.0 + 1),
            fee: env.fees().base,
            operations: vec![upload].try_into()?,
            ..Default::default()
        },
        ..Default::default()
    });
    let before = env.snapshot().to_json();
    let preview = env.simulate(&draft)?;
    if let Some(error) = preview.get("error") {
        return Err(format!("Upload simulation failed with {error}").into());
    }
    let encoded = preview["transactionData"]
        .as_str()
        .ok_or("Missing transaction data")?;
    let data = SorobanTransactionData::from_xdr_base64(encoded, Limits::none())?;
    assert_eq!(preview["minResourceFee"], data.resource_fee.to_string());
    assert!(data.resources.instructions > 0);
    assert!(
        data.resources
            .footprint
            .read_write
            .iter()
            .any(|key| matches!(key, LedgerKey::ContractCode(_)))
    );
    assert_eq!(env.snapshot().to_json(), before);
    println!(
        "Estimated {} resource stroops and {} instructions. No code was installed.",
        data.resource_fee, data.resources.instructions
    );
    Ok(())
}
