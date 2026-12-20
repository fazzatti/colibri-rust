use super::*;
use counter_client::{
    Counter,
    events::{CountChanged, CountChangedTopics},
    types::{CounterStatus, CounterSummary},
};
use protocol_client::{
    Protocol28,
    events::{DenseUpdate, SparseUpdate},
    types::State,
};
use serde_json::json;
use stellar_colibri::{Spec, Symbol, contract::ErrorScope, event::Event, hash, values::AbiResult};
use stellar_colibri_bindgen::{
    BindingSource, GenerateBindingsOptions, generate_bindings, load_binding_source,
};
use types_client::{
    Types,
    types::{Choice, User},
};
const DEMO: &[u8] =
    include_bytes!("../../../verification/fixtures/contracts/bindings_demo_contract.wasm");
const P28: &[u8] = include_bytes!(
    "../../../verification/fixtures/contracts/protocol_28_compatibility_contract.wasm"
);

#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn resolve_types_by_id_and_hash() -> TestResult {
    let c = client();
    let owner = funded(&c).await?;
    let contract = deploy(&c, &owner, HARNESS, Default::default()).await?;
    let id = contract.id()?.clone();
    let from_contract = load_binding_source(BindingSource::Contract {
        client: c.clone(),
        id: id.clone(),
    })
    .await?;
    let from_hash = load_binding_source(BindingSource::Hash {
        client: c,
        hash: Hash(hash(HARNESS)),
    })
    .await?;
    assert_eq!(from_contract.spec, Spec::from_wasm(HARNESS)?);
    assert_eq!(from_contract.spec, from_hash.spec);
    assert_eq!(
        from_contract.provenance.wasm_hash,
        from_hash.provenance.wasm_hash
    );
    assert_eq!(from_contract.provenance.contract_id, Some(id));
    assert!(from_hash.provenance.contract_id.is_none());
    let opts = GenerateBindingsOptions {
        client_name: "Types".into(),
        include_colibri: false,
        ..Default::default()
    };
    assert_eq!(
        generate_bindings(&from_contract.spec, &opts)?.files,
        generate_bindings(&from_hash.spec, &opts)?.files
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn native_reads_and_invocations() -> TestResult {
    let c = client();
    let owner = funded(&c).await?;
    let mut types = Types::from_wasm(c, HARNESS)?;
    types.upload_wasm(signed(&owner)).await?;
    types.deploy(signed(&owner), Default::default()).await?;
    let value = types.i128(42).read().await?;
    assert_eq!(value, 42);
    let result = types.i128(42).invoke(signed(&owner)).await?;
    assert_eq!(result.value, Some(42));
    assert_eq!(result.submission.return_value, Some(ScVal::from(42i128)));
    assert!(!result.submission.hash.is_empty());
    let (): () = types.void().read().await?;
    assert!(types.events()?.list().is_empty());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn native_struct_and_union() -> TestResult {
    let c = client();
    let owner = funded(&c).await?;
    let types = Types::from_contract(deploy(&c, &owner, HARNESS, Default::default()).await?)?;
    let u = User {
        id: 9,
        name: "Colibri".into(),
        tags: vec![Symbol::new("user")?],
    };
    let users = types.vec_user(vec![u.clone()]).read().await?;
    assert_eq!(users, std::slice::from_ref(&u));
    assert_eq!(types.option_user(Some(u.clone())).read().await?, Some(u));
    assert_eq!(
        types.choice(Choice::Label("blue".into())).read().await?,
        Choice::Label("blue".into())
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn increment_and_query_typed_event() -> TestResult {
    let c = client();
    let owner = funded(&c).await?;
    let counter = Counter::from_contract(deploy(&c, &owner, DEMO, Default::default()).await?)?;
    assert_eq!(counter.get_count().read().await?, 0);
    let out = counter.increment(3).invoke(signed(&owner)).await?;
    assert_eq!(out.value, Some(AbiResult::Ok(3)));
    let summary = CounterSummary {
        count: 3,
        status: CounterStatus::Counting,
    };
    assert_eq!(counter.summary().read().await?, summary);
    assert_eq!(counter.echo_summary(summary.clone()).read().await?, summary);
    assert_eq!(
        &counter.instance().await?.contract,
        &ScAddress::Contract(counter.id()?.clone())
    );
    let action = Symbol::new("increment")?;
    let filter = CountChangedTopics {
        action: Some(action.clone()),
    }
    .filter(&counter)?
    .to_raw_event_filter()?;
    let response = c
        .rpc()
        .request(
            "getEvents",
            json!({"startLedger":out.submission.ledger,"filters":[filter]}),
        )
        .await?;
    let rows = response["events"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    let event = Event::from_json(rows[0].clone())?;
    let data = CountChanged::from_event(&counter, &event)?;
    assert_eq!(
        data,
        CountChanged {
            action,
            old_count: 0,
            new_count: 3
        }
    );
    assert_eq!(event.tx_hash, out.submission.hash);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn customize_one_error_without_losing_abi_identity() -> TestResult {
    let c = client();
    let owner = funded(&c).await?;
    let counter = Counter::from_contract(deploy(&c, &owner, DEMO, Default::default()).await?)?;
    let mut errors = counter_client::constants::error_map()?;
    errors.get_mut(&1).unwrap().message = "Choose a positive increment".into();
    let mut counter = counter.with_error_map(ErrorScope::ThisContract, errors)?;
    let error = counter.increment(0).read().await.unwrap_err();
    assert!(error.is(PLG_SIM_CEM_001));
    assert_eq!(error.message, "Contract error: Choose a positive increment");
    let context = &error.data().unwrap()["match"];
    assert_eq!(context["category"], "CounterError");
    assert_eq!(context["name"], "InvalidIncrement");
    assert!(
        counter
            .load_contract_errors(ErrorScope::ThisContract)
            .await
            .unwrap_err()
            .is(CONTR_012)
    );
    assert_eq!(counter.invoke_pipe.plugins().count(), 1);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn customized_errors_contract() -> TestResult {
    let c = client();
    let owner = funded(&c).await?;
    let deployed = deploy(&c, &owner, ERRORS, Default::default()).await?;
    let id = deployed.id()?.clone();
    let loaded = load_binding_source(BindingSource::Contract {
        client: c.clone(),
        id: id.clone(),
    })
    .await?;
    assert_eq!(loaded.spec, errors_client::constants::spec()?);
    let mut errors = errors_client::constants::error_map()?;
    errors.get_mut(&265).unwrap().message = "Prepared custom message".into();
    let bound = errors_client::Errors::from_id(c, id.clone())?
        .with_error_map(ErrorScope::ThisContract, errors)?;
    let e = bound.trigger_by_code(265).read().await.unwrap_err();
    assert!(e.is(PLG_SIM_CEM_001));
    assert_eq!(e.message, "Contract error: Prepared custom message");
    assert_eq!(e.data().unwrap()["match"]["contractId"], id.to_string());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn generated_constructor() -> TestResult {
    use token_client::Token;
    let c = client();
    let owner = funded(&c).await?;
    let args = Token::constructor(owner.address(), owner.address())?;
    let contract = deploy(&c, &owner, TOKEN, args).await?;
    let token = Token::from_contract(contract)?;
    let balance = token.balance(owner.address()).read().await?;
    assert!(balance > 0);
    assert_eq!(token.total_supply().read().await?, balance);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn sparse_and_dense_updates_from_rpc() -> TestResult {
    let c = client();
    let owner = funded(&c).await?;
    let contract = deploy(&c, &owner, P28, Default::default()).await?;
    let typed = Protocol28::from_contract(contract)?;
    let state = State {
        a: None,
        b: 7,
        c: None,
    };
    assert_eq!(typed.echo(state.clone()).read().await?, state);
    let out = typed.updates(None, 7).invoke(signed(&owner)).await?;
    let filter = protocol_client::events::SparseUpdateTopics::default()
        .filter(&typed)?
        .to_raw_event_filter()?;
    let events = c
        .rpc()
        .request(
            "getEvents",
            json!({"startLedger":out.submission.ledger,"filters":[filter]}),
        )
        .await?;
    let rows = events["events"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    let sparse = Event::from_json(rows[0].clone())?;
    let dense = Event::from_json(rows[1].clone())?;
    assert_ne!(sparse.scval_value, dense.scval_value);
    assert_eq!(
        SparseUpdate::from_event(&typed, &sparse)?,
        SparseUpdate { a: None, b: 7 }
    );
    assert_eq!(
        DenseUpdate::from_event(&typed, &dense)?,
        DenseUpdate { a: None, b: 7 }
    );
    Ok(())
}
use std::fs;
use stellar_colibri_bindgen::cli::{self, Terminal};

#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn generate_by_contract_id_with_custom_network() -> TestResult {
    let c = client();
    let owner = funded(&c).await?;
    let deployed = deploy(&c, &owner, DEMO, Default::default()).await?;
    let tmp = tempfile::tempdir()?;
    let args = vec![
        "--contract-id".into(),
        deployed.id()?.to_string(),
        "--network".into(),
        "custom".into(),
        "--rpc-url".into(),
        c.network().require_rpc_url()?.to_string(),
        "--network-passphrase".into(),
        c.passphrase().into(),
        "--allow-http".into(),
        "--non-interactive".into(),
        "--out".into(),
        tmp.path().to_string_lossy().to_string(),
        "--include-provenance".into(),
    ];
    let output = cli::run_cli(&args, &mut Terminal::default())
        .await?
        .unwrap();
    assert!(output.written.contains(&"mod.rs".into()));
    let metadata = fs::read_to_string(tmp.path().join("constants.rs"))?;
    assert!(metadata.contains(&deployed.id()?.to_string()));
    assert!(metadata.contains(&hex::encode(hash(DEMO))));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn generate_by_hash_with_custom_network() -> TestResult {
    let c = client();
    let owner = funded(&c).await?;
    let mut contract = c.wasm(HARNESS);
    contract.upload_wasm(signed(&owner)).await?;
    let tmp = tempfile::tempdir()?;
    let args = vec![
        "--wasm-hash".into(),
        hex::encode(hash(HARNESS)),
        "--network".into(),
        "custom".into(),
        "--rpc-url".into(),
        c.network().require_rpc_url()?.to_string(),
        "--network-passphrase".into(),
        c.passphrase().into(),
        "--allow-http".into(),
        "--non-interactive".into(),
        "--out".into(),
        tmp.path().to_string_lossy().to_string(),
        "--client-name".into(),
        "Types".into(),
        "--no-colibri".into(),
    ];
    let output = cli::run_cli(&args, &mut Terminal::default())
        .await?
        .unwrap();
    assert!(output.written.contains(&"mod.rs".into()));
    let generated = fs::read_to_string(tmp.path().join("client.rs"))?;
    assert_eq!(
        generated,
        include_str!("../../../verification/generated/types/client.rs")
    );
    Ok(())
}
