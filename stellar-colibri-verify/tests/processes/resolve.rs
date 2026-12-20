use super::*;
use stellar_colibri::{
    ledger::keys,
    values,
    xdr::{ContractExecutable, ScVal},
};
use support::{Rpc, batch, code, contract_data, instance};

struct Reply(Result<ResolvedVerificationTarget>);
#[async_trait]
impl VerificationTargetResolver for Reply {
    async fn resolve(&self, _: &VerificationTarget) -> Result<ResolvedVerificationTarget> {
        self.0.clone()
    }
}

#[tokio::test]
async fn begins_with_target_logs_and_network() {
    let d = dependencies(Options {
        network: Some(NetworkConfig::testnet().into()),
        ..options()
    });
    let state = resolve_verification_target(Input::new(d, Arc::new(request())))
        .await
        .unwrap();
    let t = data(&state);
    assert_eq!(t.wasm.as_ref(), V1);
    assert_eq!(t.wasm_hash, sha256_hex(V1));
    let e = state.evidence();
    assert_eq!(
        e.network.as_ref().unwrap().input,
        NetworkInput::NetworkConfig
    );
    assert_eq!(e.target.as_ref().unwrap().wasm_length, Some(V1.len()));
    assert_eq!(e.logs[0].code, "BLDV_TARGET_RESOLUTION_STARTED");
    assert_eq!(e.logs[1].code, "BLDV_TARGET_RESOLVED");
    assert_eq!(e.observed_at, "2030-01-02T00:00:00Z");
}

#[tokio::test]
async fn stellar_asset_completes_before_any_build_work() {
    let id = ContractId(Hash([1; 32]));
    let rpc = Rpc::new([batch([instance(&id, ContractExecutable::StellarAsset)])]);
    let d = dependencies(Options {
        target_resolver: None,
        network: Some(VerificationNetwork::Rpc {
            rpc: rpc.rpc(),
            network_passphrase: "A".into(),
        }),
        ..options()
    });
    let req = Request::strict(VerificationTarget::contract(id));
    let state = resolve_verification_target(Input::new(d, Arc::new(req)))
        .await
        .unwrap();
    assert_eq!(state.evidence().logs[1].code, "BLDV_TARGET_IS_SAC");
    assert!(matches!(
        state,
        Complete(Report::NotApplicable {
            reason: NotApplicableReason::StellarAssetContract,
            target_wasm_hash: None,
            ..
        })
    ));
}

#[tokio::test]
async fn retains_opaque_executable_tag_and_observation() {
    let id = ContractId(Hash([2; 32]));
    let tag = keys::external_reference(&id.to_string(), &[0, 255, 3]).unwrap();
    let hash = stellar_colibri::hash(V1);
    let rpc = Rpc::new([
        batch([contract_data(
            &id,
            ScVal::ExecutableTag(tag.tag.clone()),
            values::bytes(hash).unwrap(),
        )]),
        batch([code(hash, V1)]),
    ]);
    let d = dependencies(Options {
        target_resolver: None,
        network: Some(VerificationNetwork::Rpc {
            rpc: rpc.rpc(),
            network_passphrase: "A".into(),
        }),
        ..options()
    });
    let state = resolve_verification_target(Input::new(
        d,
        Arc::new(Request::strict(VerificationTarget::external(tag))),
    ))
    .await
    .unwrap();
    let ev = state
        .evidence()
        .target
        .as_ref()
        .unwrap()
        .external_reference
        .as_ref()
        .unwrap();
    assert_eq!(ev.tag.value, "AP8D");
    assert_eq!(ev.executable_owner, id.to_string());
    assert!(ev.reference.observed_at_ledger > 0);
    assert_eq!(data(&state).wasm.as_ref(), V1);
}

#[tokio::test]
async fn invalid_runtime_request_keeps_private_fields_out_of_diagnostics() {
    let a = Arc::new(Adapters::default());
    let verifier = ContractBuildVerifier::new(a.options()).unwrap();
    let err = verifier
        .verify_json(json!({"target":{"bogus":"do-not-include"}}))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_093));
    assert_eq!(err.data().unwrap()["input"], json!({"request":"invalid"}));
    assert!(a.calls().is_empty());
}

#[tokio::test]
async fn preserves_provider_code_and_accumulates_evidence() {
    let d = dependencies(Options {
        target_resolver: Some(Arc::new(Reply(Err(BLDV_052.data(json!({"extra":1})))))),
        ..options()
    });
    let err = resolve_verification_target(Input::new(d, Arc::new(request())))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_052));
    let details = err.data().unwrap();
    assert_eq!(details["extra"], 1);
    assert_eq!(details["logs"][0]["code"], "BLDV_TARGET_RESOLUTION_STARTED");
    assert_eq!(details["evidence"]["logs"], details["logs"]);
    assert_eq!(details["input"], request().redacted());
}

#[tokio::test]
async fn wraps_non_verification_error_at_target_boundary() {
    let d = dependencies(Options {
        target_resolver: Some(Arc::new(Reply(Err(unexpected())))),
        ..options()
    });
    let err = resolve_verification_target(Input::new(d, Arc::new(request())))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_077));
    assert!(std::error::Error::source(&err).is_some());
}

#[tokio::test]
async fn a_lying_target_provider_cannot_bypass_the_hash_check() {
    let mut target = ResolvedVerificationTarget::from_wasm(V1, None, "now".into());
    if let ResolvedVerificationTarget::Wasm { evidence, .. } = &mut target {
        evidence.wasm_hash = Some(sha256_hex(V2))
    }
    let d = dependencies(Options {
        target_resolver: Some(Arc::new(Reply(Ok(target)))),
        ..options()
    });
    let err = resolve_verification_target(Input::new(d, Arc::new(request())))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_049));
    assert_eq!(err.data().unwrap()["actual"], sha256_hex(V1));
}

#[tokio::test]
async fn clock_failure_is_captured_with_the_stage_specific_code() {
    let err = resolve_verification_target(Input::new(panic_clock(), Arc::new(request())))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_077));
}

#[tokio::test]
async fn strict_logger_can_stop_resolution_before_the_first_provider() {
    let err = resolve_verification_target(Input::new(strict_logger(), Arc::new(request())))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_074));
    assert!(err.data().unwrap()["logs"].as_array().unwrap().is_empty());
}
struct FinalLogger;
#[async_trait]
impl VerificationLogger for FinalLogger {
    async fn log(&self, e: &VerificationLogEvent) -> Result<()> {
        if e.code == "BLDV_TARGET_RESOLUTION_STARTED" {
            Ok(())
        } else {
            Err(unexpected())
        }
    }
}

#[tokio::test]
async fn refusal_to_log_resolved_wasm_retains_observed_hash() {
    let d = dependencies(Options {
        logger: Some(Arc::new(FinalLogger)),
        strict_logger: true,
        ..options()
    });
    let err = resolve_verification_target(Input::new(d, Arc::new(request())))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_074));
    assert_eq!(
        err.data().unwrap()["evidence"]["target"]["wasmHash"],
        sha256_hex(V1)
    );
}

#[tokio::test]
async fn refusal_to_log_resolved_sac_retains_contract_id() {
    let id = ContractId(Hash([1; 32]));
    let rpc = Rpc::new([batch([instance(&id, ContractExecutable::StellarAsset)])]);
    let d = dependencies(Options {
        target_resolver: None,
        network: Some(VerificationNetwork::Rpc {
            rpc: rpc.rpc(),
            network_passphrase: "A".into(),
        }),
        logger: Some(Arc::new(FinalLogger)),
        strict_logger: true,
        ..options()
    });
    let req = Request::strict(VerificationTarget::contract(id.clone()));
    let err = resolve_verification_target(Input::new(d, Arc::new(req)))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_074));
    assert_eq!(
        err.data().unwrap()["evidence"]["target"]["contractId"],
        id.to_string()
    );
}
