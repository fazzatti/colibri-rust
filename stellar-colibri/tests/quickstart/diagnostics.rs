use super::*;
use serde_json::json;
use std::error::Error;
use stellar_colibri::{
    ColibriError, Contract, Spec,
    contract::ErrorScope,
    plugins::{ContractErrorMatcher, KnownContractError, MatchStrategy},
    processes::{FailedSimulation, Issuer},
};
use tokio::sync::OnceCell;

static PAIR: OnceCell<(LocalSigner, ContractId, ContractId)> = OnceCell::const_new();
async fn contracts(c: &Client) -> stellar_colibri::Result<(TransactionConfig, Contract, Contract)> {
    let (user, caller, target) = PAIR
        .get_or_try_init(|| async {
            let user = funded(c).await?;
            let mut first = deploy(c, &user, ERRORS, Default::default()).await?;
            let caller = first.id()?.clone();
            first
                .deploy(TransactionConfig::signed_by(&user), Default::default())
                .await?;
            Ok::<_, ColibriError>((user, caller, first.id()?.clone()))
        })
        .await?;
    let spec = Spec::from_wasm(ERRORS)?;
    Ok((
        TransactionConfig::signed_by(user),
        c.contract(caller.clone()).with_spec(spec.clone()),
        c.contract(target.clone()).with_spec(spec),
    ))
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn known_invocation_error() -> TestResult {
    let (config, _, mut contract) = contracts(&client()).await?;
    contract
        .load_contract_errors(ErrorScope::ThisContract)
        .await?;
    let e = contract
        .invoke("trigger_by_code", &json!({"error_code":265}), config)
        .await
        .unwrap_err();
    assert!(e.is(PLG_SIM_CEM_001), "{e:?}");
    assert_eq!(e.message, "Contract error: TwoHundredSixtyFive");
    assert_eq!(e.data().unwrap()["match"]["code"], 265);
    assert!(
        e.source()
            .unwrap()
            .downcast_ref::<ColibriError>()
            .unwrap()
            .is(SIM_004)
    );
    assert!(e.diagnostic.as_ref().unwrap().root_cause.contains("265"));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn known_read_error() -> TestResult {
    let (_, _, mut contract) = contracts(&client()).await?;
    contract.load_contract_errors(MatchStrategy::Any).await?;
    let e = contract
        .read("trigger_by_code", &json!({"error_code":3477}))
        .await
        .unwrap_err();
    assert!(e.is(PLG_SIM_CEM_001), "{e:?}");
    assert_eq!(e.data().unwrap()["match"]["code"], 3477);
    assert_eq!(
        e.data().unwrap()["match"]["contractId"],
        contract.id()?.to_string()
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn pipeline_matcher() -> TestResult {
    let (config, _, mut contract) = contracts(&client()).await?;
    let matcher =
        ContractErrorMatcher::new([(265, KnownContractError::new("Known rejection"))].into());
    contract.invoke_pipe = contract.invoke_pipe.with_plugin(matcher);
    let e = contract
        .invoke("trigger_by_code", &json!({"error_code":265}), config)
        .await
        .unwrap_err();
    assert!(e.is(PLG_SIM_CEM_001));
    assert_eq!(e.data().unwrap()["match"]["message"], "Known rejection");
    assert_eq!(e.data().unwrap()["match"]["issuedFrom"], "root-invocation");
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn rethrow_wins_over_nested_mapping() -> TestResult {
    let (config, mut caller, target) = contracts(&client()).await?;
    caller.load_contract_errors(MatchStrategy::Any).await?;
    let e=caller.invoke("trigger_cross_rethrow_code",&json!({"target_contract":target.id()?.to_string(),"target_error_code":1,"rethrow_error_code":265}),config).await.unwrap_err();
    assert!(e.is(PLG_SIM_CEM_001));
    assert_eq!(e.data().unwrap()["match"]["code"], 265);
    assert_eq!(
        e.data().unwrap()["match"]["contractId"],
        caller.id()?.to_string()
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn unmapped_original_failure() -> TestResult {
    let (config, _, mut contract) = contracts(&client()).await?;
    let matcher =
        ContractErrorMatcher::new([(1, KnownContractError::new("another failure"))].into());
    contract.invoke_pipe = contract.invoke_pipe.with_plugin(matcher);
    let e = contract
        .invoke("trigger_by_code", &json!({"error_code":265}), config)
        .await
        .unwrap_err();
    assert!(e.is(SIM_004));
    assert_eq!(e.data().unwrap()["contractError"]["code"], 265);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn direct_contract_error() -> TestResult {
    let (config, _, target) = contracts(&client()).await?;
    let e = target
        .invoke("trigger_by_code", &json!({"error_code":1}), config)
        .await
        .unwrap_err();
    assert!(e.is(SIM_004), "{e:?}");
    assert_eq!(
        e.message,
        "Transaction simulation failed with contract error #1!"
    );
    let f = FailedSimulation::from_error(&e).unwrap();
    assert_eq!(
        f.contract_error.as_ref().unwrap().matching_event_indexes,
        [1, 2]
    );
    assert_eq!(
        f.contract_error_stack[0].issued_from,
        Issuer::RootInvocation
    );
    assert_eq!(&f.contract_error_stack[0].contract_id, target.id()?);
    assert_eq!(
        f.root_invocation.as_ref().unwrap().function_name,
        "trigger_by_code"
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn direct_code_265() -> TestResult {
    let (config, _, target) = contracts(&client()).await?;
    let e = target
        .invoke("trigger_by_code", &json!({"error_code":265}), config)
        .await
        .unwrap_err();
    assert!(e.is(SIM_004));
    let data = e.data().unwrap();
    assert_eq!(data["contractError"]["code"], 265);
    assert_eq!(data["contractError"]["matchingEventIndexes"], json!([1, 2]));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn direct_code_3477() -> TestResult {
    let (config, _, target) = contracts(&client()).await?;
    let e = target
        .invoke("trigger_by_code", &json!({"error_code":3477}), config)
        .await
        .unwrap_err();
    assert!(e.is(SIM_004));
    assert_eq!(e.data().unwrap()["contractError"]["code"], 3477);
    assert_eq!(
        e.data().unwrap()["contractErrorStack"][0]["issuedFrom"],
        "root-invocation"
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn direct_code_65535() -> TestResult {
    let (config, _, target) = contracts(&client()).await?;
    let e = target
        .invoke("trigger_by_code", &json!({"error_code":65535}), config)
        .await
        .unwrap_err();
    assert!(e.is(SIM_004));
    assert_eq!(e.data().unwrap()["contractError"]["code"], 65535);
    assert_eq!(
        e.data().unwrap()["contractError"]["source"],
        "simulation-error-string"
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn direct_code_700001() -> TestResult {
    let (config, _, target) = contracts(&client()).await?;
    let e = target
        .invoke("trigger_by_code", &json!({"error_code":700001}), config)
        .await
        .unwrap_err();
    assert!(e.is(SIM_004));
    assert_eq!(e.data().unwrap()["contractError"]["code"], 700001);
    assert_eq!(
        e.data().unwrap()["rootInvocation"]["contractId"],
        target.id()?.to_string()
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn unstructured_panic() -> TestResult {
    let (config, _, target) = contracts(&client()).await?;
    let e = target
        .invoke(
            "trigger_generic",
            &json!({"message":"plain panic path"}),
            config,
        )
        .await
        .unwrap_err();
    assert!(e.is(SIM_001));
    let f = FailedSimulation::from_error(&e).unwrap();
    assert!(f.contract_error.is_none());
    assert!(f.contract_error_stack.is_empty());
    assert!(!f.diagnostic_events.is_empty());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn nested_contract_error() -> TestResult {
    let (config, caller, target) = contracts(&client()).await?;
    let e = caller
        .invoke(
            "trigger_cross_contract_by_code",
            &json!({"target_contract":target.id()?.to_string(),"error_code":1}),
            config,
        )
        .await
        .unwrap_err();
    assert!(e.is(SIM_004), "{e:?}");
    let f = FailedSimulation::from_error(&e).unwrap();
    assert_eq!(
        f.contract_error.as_ref().unwrap().matching_event_indexes,
        [2, 3, 5, 6]
    );
    assert_eq!(&f.contract_error_stack[0].contract_id, target.id()?);
    assert_eq!(f.contract_error_stack[0].issued_from, Issuer::SubInvocation);
    assert_eq!(&f.contract_error_stack[2].contract_id, caller.id()?);
    assert_eq!(
        f.contract_error_stack[2].issued_from,
        Issuer::RootInvocation
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn nested_panic() -> TestResult {
    let (config, caller, target) = contracts(&client()).await?;
    let e=caller.invoke("trigger_cross_contract_generic",&json!({"target_contract":target.id()?.to_string(),"message":"cross-contract panic path"}),config).await.unwrap_err();
    assert!(e.is(SIM_001), "{e:?}");
    let f = FailedSimulation::from_error(&e).unwrap();
    assert!(f.contract_error.is_none());
    assert!(f.contract_error_stack.is_empty());
    assert!(!f.diagnostic_events.is_empty());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn rethrow_error_stack() -> TestResult {
    let (config, caller, target) = contracts(&client()).await?;
    let e=caller.invoke("trigger_cross_rethrow_code",&json!({"target_contract":target.id()?.to_string(),"target_error_code":1,"rethrow_error_code":265}),config).await.unwrap_err();
    assert!(e.is(SIM_004));
    let f = FailedSimulation::from_error(&e).unwrap();
    assert_eq!(
        f.contract_error.as_ref().unwrap().matching_event_indexes,
        [6, 7]
    );
    assert_eq!(
        f.contract_error_stack
            .iter()
            .map(|i| i.code)
            .collect::<Vec<_>>(),
        [1, 1, 1, 265, 265]
    );
    assert_eq!(&f.contract_error_stack[0].contract_id, target.id()?);
    assert_eq!(
        &f.root_invocation.as_ref().unwrap().contract_id,
        caller.id()?
    );
    Ok(())
}
