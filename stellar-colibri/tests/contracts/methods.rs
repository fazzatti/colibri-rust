use super::*;
use stellar_colibri::Result;
struct Echo(ScVal);
impl MethodInput for Echo {
    type Output = u32;
    const NAME: &'static str = "u32";
    fn encode(&self) -> Result<Vec<ScVal>> {
        Ok(vec![self.0.clone()])
    }
}

#[test]
fn typed_call_keeps_canonical_name_and_xdr() {
    let contract = bound();
    let method = contract.method(&Echo(ScVal::U32(42)));
    assert_eq!(method.name(), "u32");
    let call = method.call().unwrap();
    assert_eq!(call.args.as_slice(), [ScVal::U32(42)]);
    assert_eq!(call.contract_id, id());
}

#[test]
fn independent_source_and_authorizations() {
    let source = signer().public_key();
    let op = bound()
        .method(&Echo(ScVal::U32(42)))
        .source(source.clone())
        .with_auth(vec![Default::default()])
        .operation()
        .unwrap();
    assert_eq!(op.source_account, Some(source.into()));
    let OperationBody::InvokeHostFunction(op) = op.body else {
        panic!()
    };
    assert_eq!(op.auth.len(), 1);
}

#[test]
fn requires_loaded_spec() {
    let err = client()
        .contract(id())
        .method(&Echo(ScVal::U32(42)))
        .call()
        .unwrap_err();
    assert!(err.is(CONTR_005));
}

#[tokio::test]
async fn mismatched_read_returns_before_network() {
    let err = bound()
        .method(&Echo(ScVal::Bool(true)))
        .read()
        .await
        .unwrap_err();
    assert!(err.code.starts_with("SV_"));
}

#[tokio::test]
async fn mismatched_submission_returns_before_signing() {
    let err = bound()
        .method(&Echo(ScVal::Bool(true)))
        .invoke(config())
        .await
        .unwrap_err();
    assert!(err.code.starts_with("SV_"));
}

#[tokio::test]
async fn reads_with_existing_pipeline() {
    let rpc = Rpc::new([simulate(ScVal::U32(42))]);
    let contract = rpc.client().contract(id()).with_spec(spec());
    assert_eq!(
        contract.method(&Echo(ScVal::U32(42))).read().await.unwrap(),
        42
    );
    assert_eq!(rpc.called(), ["simulateTransaction"]);
}

#[tokio::test]
async fn typed_invocation_retains_original_receipt() {
    let rpc = invoke_rpc(ScVal::U32(42));
    let contract = rpc.client().contract(id()).with_spec(spec());
    let out = contract
        .method(&Echo(ScVal::U32(42)))
        .invoke(config())
        .await
        .unwrap();
    assert_eq!(out.value, Some(42));
    assert_eq!(out.submission.return_value, Some(ScVal::U32(42)));
    assert_eq!(out.submission.ledger, 411);
}

#[test]
fn decode_prior_receipt_without_resubmission() {
    let receipt = response(ScVal::U32(42));
    let result = bound()
        .method(&Echo(ScVal::U32(42)))
        .decode(receipt.clone())
        .unwrap();
    assert_eq!(result.submission, receipt);
    assert_eq!(result.value, Some(42));
}
