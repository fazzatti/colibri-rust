use super::*;
use stellar_colibri::{signer::transaction_hash, transaction as tx, xdr::*};
fn auth(credentials: SorobanCredentials) -> SorobanAuthorizationEntry {
    SorobanAuthorizationEntry {
        credentials,
        ..Default::default()
    }
}
fn address() -> SorobanAddressCredentials {
    SorobanAddressCredentials {
        nonce: i64::MAX,
        signature_expiration_ledger: 180,
        signature: ScVal::U32(50_123),
        ..Default::default()
    }
}
fn signed() -> TransactionEnvelope {
    let mut envelope = TransactionV1Envelope::default();
    envelope.tx.operations = vec![call()].try_into().unwrap();
    envelope.tx.fee = 120;
    envelope.tx.ext = TransactionExt::V1(SorobanTransactionData {
        resources: SorobanResources {
            instructions: 199,
            ..Default::default()
        },
        ..Default::default()
    });
    envelope.signatures = vec![DecoratedSignature {
        hint: SignatureHint([1; 4]),
        signature: Signature(vec![42; 64].try_into().unwrap()),
    }]
    .try_into()
    .unwrap();
    TransactionEnvelope::Tx(envelope)
}
fn function(f: HostFunction) -> OperationEvidence {
    OperationEvidence::from_operation(&Operation {
        body: OperationBody::InvokeHostFunction(InvokeHostFunctionOp {
            host_function: f,
            ..Default::default()
        }),
        ..Default::default()
    })
}

#[test]
fn fee_bump_contains_both_transaction_ids() {
    let inner = signed();
    let payer = MuxedAccount::Ed25519(Uint256([3; 32]));
    let outer = tx::wrap_fee_bump(&inner, payer.clone(), 200).unwrap();
    let mut e = ExecutionEvidence::default();
    detailed().submitted(&outer, "pass", &mut e);
    assert_eq!(
        e.hash,
        Some(hex::encode(transaction_hash(&outer, "pass").unwrap()))
    );
    assert_eq!(
        e.inner_hash,
        Some(hex::encode(transaction_hash(&inner, "pass").unwrap()))
    );
    assert_ne!(e.hash, e.inner_hash);
    assert_eq!(e.chain, ChainStatus::Unknown);
    let s = e.submitted.unwrap();
    assert_eq!(s["resourceBudget"]["instructions"], 199);
    assert_eq!(s["source"], payer.to_string());
    assert_eq!(s["maxFee"], "400");
    assert!(s["envelopeBytes"].as_u64().unwrap() > 64);
}

#[test]
fn signed_envelope_is_not_retained() {
    let tx = signed();
    let mut e = ExecutionEvidence::default();
    detailed().submitted(&tx, "pass", &mut e);
    assert_eq!(e.inner_hash, None);
    let data = serde_json::to_string(&e).unwrap();
    assert!(!data.contains("signatures"));
    assert!(!data.contains(&encoded(&tx)));
    assert_eq!(e.submitted.unwrap()["maxFee"], "120");
}

#[test]
fn legacy_envelope_without_budget() {
    let mut e = ExecutionEvidence::default();
    detailed().submitted(
        &TransactionEnvelope::TxV0(Default::default()),
        "pass",
        &mut e,
    );
    assert!(e.submitted.unwrap().get("resourceBudget").is_none());
}

#[test]
fn classic_envelope_without_budget() {
    let mut e = ExecutionEvidence::default();
    detailed().submitted(&TransactionEnvelope::Tx(Default::default()), "pass", &mut e);
    assert!(e.submitted.unwrap().get("resourceBudget").is_none());
}

#[test]
fn budget_and_fee_disabled() {
    let mut e = ExecutionEvidence::default();
    TestRecorder::default().submitted(&signed(), "pass", &mut e);
    let data = e.submitted.unwrap();
    assert!(data.get("resourceBudget").is_none());
    assert!(data.get("maxFee").is_none());
}

#[test]
fn excessive_nesting_has_no_hash_or_size() {
    let mut e = ExecutionEvidence::default();
    let r = detailed();
    r.submitted(&support::deep_envelope(), "pass", &mut e);
    assert_eq!(e.hash, None);
    assert!(e.submitted.unwrap().get("envelopeBytes").is_none());
    assert_eq!(r.report().diagnostics.len(), 1);
}

#[test]
fn no_authorization_capture_unless_requested() {
    assert_eq!(
        TestRecorder::default().authorization(&[auth(SorobanCredentials::Address(address()))]),
        None
    );
}

#[test]
fn summary_collects_only_type_and_count() {
    let mut opts = configured();
    opts.authorization.level = Detail::Summary;
    let r = TestRecorder::new(opts).unwrap();
    let summary = r
        .authorization(&[
            auth(SorobanCredentials::SourceAccount),
            auth(SorobanCredentials::AddressV2(address())),
        ])
        .unwrap();
    assert_eq!(
        summary,
        json!({"types":["sorobanCredentialsSourceAccount","sorobanCredentialsAddressV2"],"entries":2})
    );
}

#[test]
fn full_source_account_has_no_address() {
    let data = detailed()
        .authorization(&[auth(SorobanCredentials::SourceAccount)])
        .unwrap();
    assert!(data[0].get("address").is_none());
    assert!(data[0]["invocation"].is_object());
}

#[test]
fn full_details_keep_nonce_as_string_but_no_signatures() {
    let data = detailed()
        .authorization(&[auth(SorobanCredentials::Address(address()))])
        .unwrap();
    assert_eq!(data[0]["nonce"], i64::MAX.to_string());
    assert_eq!(data[0]["expiresAtLedger"], 180);
    assert!(data[0].get("encodedEntry").is_none());
    assert!(!data.to_string().contains("50123"));
}

#[test]
fn delegated_credentials_expose_parent_address() {
    let entry = auth(SorobanCredentials::AddressWithDelegates(
        SorobanAddressCredentialsWithDelegates {
            address_credentials: address(),
            ..Default::default()
        },
    ));
    let data = detailed().authorization(&[entry]).unwrap();
    assert_eq!(data[0]["address"], address().address.to_string());
    assert_eq!(data[0]["type"], "sorobanCredentialsAddressWithDelegates");
}

#[test]
fn explicit_signature_opt_in_preserves_native_xdr() {
    let entry = auth(SorobanCredentials::AddressV2(address()));
    let mut opts = configured();
    opts.authorization.signatures = true;
    let data = TestRecorder::new(opts)
        .unwrap()
        .authorization(std::slice::from_ref(&entry))
        .unwrap();
    assert_eq!(data[0]["encodedEntry"], encoded(&entry));
}

#[test]
fn excessive_authorization_depth_is_diagnostic() {
    let tx = support::deep_envelope();
    let OperationBody::InvokeHostFunction(op) = &tx::operations(&tx)[0].body else {
        panic!()
    };
    let r = detailed();
    let data = r.authorization(&op.auth).unwrap();
    assert!(data[0].get("invocation").is_none());
    assert_eq!(r.report().diagnostics.len(), 1);
}

#[test]
fn method_and_contract_are_reset_on_classic_operations() {
    let mut exec = ExecutionEvidence::default();
    exec.operations(&[call()]);
    assert_eq!(exec.method.as_deref(), Some("balance"));
    assert_eq!(exec.contract, Some(ContractId(Hash([5; 32])).to_string()));
    exec.operations(&[Operation::default()]);
    assert_eq!(exec.method, None);
    assert_eq!(exec.contract, None);
}

#[test]
fn upload_classified_without_retaining_code() {
    let op = function(HostFunction::UploadContractWasm(
        vec![2, 3, 4].try_into().unwrap(),
    ));
    assert_eq!(
        op.host_function.as_deref(),
        Some("hostFunctionTypeUploadContractWasm")
    );
    assert_eq!(op.kind, "invokeHostFunction");
    assert!(op.contract.is_none());
}

#[test]
fn legacy_deployment() {
    let op = function(HostFunction::CreateContract(Default::default()));
    assert_eq!(
        op.host_function.as_deref(),
        Some("hostFunctionTypeCreateContract")
    );
}

#[test]
fn constructor_deployment() {
    let op = function(HostFunction::CreateContractV2(Default::default()));
    assert_eq!(
        op.host_function.as_deref(),
        Some("hostFunctionTypeCreateContractV2")
    );
}

#[test]
fn restore_classified() {
    let op = OperationEvidence::from_operation(&Operation {
        body: OperationBody::RestoreFootprint(Default::default()),
        ..Default::default()
    });
    assert_eq!(op.kind, "restoreFootprint");
}

#[test]
fn extension_target() {
    let op = OperationEvidence::from_operation(&Operation {
        body: OperationBody::ExtendFootprintTtl(ExtendFootprintTtlOp {
            extend_to: 13,
            ..Default::default()
        }),
        ..Default::default()
    });
    assert_eq!(op.extend_to, Some(13));
}
