use super::*;
fn key(address: ScAddress, key: ScVal) -> LedgerKey {
    LedgerKey::ContractData(LedgerKeyContractData {
        contract: address,
        key,
        durability: ContractDataDurability::Temporary,
    })
}
fn nonce(address: ScAddress) -> LedgerKey {
    key(address, ScVal::LedgerKeyNonce(ScNonceKey { nonce: 42 }))
}
fn instance(id: ContractId) -> LedgerKey {
    key(ScAddress::Contract(id), ScVal::LedgerKeyContractInstance)
}
fn restore(ledger_key: LedgerKey) -> Value {
    let mut data = success();
    data["restorePreamble"] =
        json!({"transactionData":footprint(vec![],vec![ledger_key]),"minResourceFee":"300"});
    data
}

#[test]
fn allows_role_nonces_and_verifier_instance() {
    let allowed = [
        wallet_address(),
        server().address(),
        domain_signer().address(),
    ];
    let keys = [
        nonce(wallet_address()),
        nonce(server().address()),
        nonce(domain_signer().address()),
        instance(contract()),
    ];
    validate_sep45_footprint(&keys, &allowed, &contract()).unwrap();
}

#[test]
fn rejects_non_contract_data_write() {
    let e = validate_sep45_footprint(&[LedgerKey::Account(Default::default())], &[], &contract())
        .unwrap_err();
    assert!(e.is(SEP45_SIM_UNSAFE_FOOTPRINT));
}

#[test]
fn rejects_unrelated_nonce_write() {
    let e = validate_sep45_footprint(&[nonce(user().address())], &[wallet_address()], &contract())
        .unwrap_err();
    assert!(e.is(SEP45_SIM_UNSAFE_FOOTPRINT));
}

#[test]
fn rejects_unrelated_instance_write() {
    let e = validate_sep45_footprint(&[instance(wallet())], &[wallet_address()], &contract())
        .unwrap_err();
    assert!(e.is(SEP45_SIM_INVALID_RESTORATION));
}

#[test]
fn rejects_arbitrary_key_even_for_authorized_address() {
    let e = validate_sep45_footprint(
        &[key(wallet_address(), ScVal::U32(1))],
        &[wallet_address()],
        &contract(),
    )
    .unwrap_err();
    assert!(e.is(SEP45_SIM_UNSAFE_FOOTPRINT));
}

#[tokio::test]
async fn enforces_mode_and_retains_receipt() -> Result<()> {
    let read = LedgerKey::Account(Default::default());
    let write = nonce(wallet_address());
    let mut reply = success();
    reply["transactionData"] = json!(footprint(vec![read.clone()], vec![write.clone()]));
    let r = Rpc::new([latest(101), reply]);
    let challenge = authorized45().await;
    let proof = simulate_sep45_challenge(&challenge, &r.rpc()).await?;
    assert_eq!(r.called(), ["getLatestLedger", "simulateTransaction"]);
    let params = r.params(1);
    assert_eq!(params["authMode"], "enforce");
    assert_eq!(params["useUpgradedAuth"], false);
    assert_eq!(proof.latest_ledger, 101);
    assert_eq!(proof.read_only_footprint, [wire::base64(&read)?]);
    assert_eq!(proof.read_write_footprint, [wire::base64(&write)?]);
    assert_eq!(params["transaction"], proof.transaction_xdr);
    let TransactionEnvelope::Tx(env) = wire::from_base64(&proof.transaction_xdr)? else {
        unreachable!()
    };
    assert!(env.signatures.is_empty());
    assert_eq!(env.tx.seq_num.0, 0);
    assert_eq!(env.tx.fee, 100);
    let OperationBody::InvokeHostFunction(op) = &env.tx.operations[0].body else {
        unreachable!()
    };
    assert_eq!(&op.auth, challenge.entries());
    let HostFunction::InvokeContract(args) = &op.host_function else {
        unreachable!()
    };
    assert_eq!(args.function_name.0.as_slice(), b"web_auth_verify");
    assert_eq!(args.contract_address, ScAddress::Contract(contract()));
    assert_eq!(args.args[0], challenge.verified().invocation_argument);
    Ok(())
}

#[tokio::test]
async fn accepts_restoring_verifier() {
    let r = Rpc::new([latest(101), restore(instance(contract()))]);
    let result = simulate_sep45_challenge(&authorized45().await, &r.rpc())
        .await
        .unwrap();
    assert!(result.read_write_footprint.is_empty());
}

#[tokio::test]
async fn rejects_other_restore_write() {
    let r = Rpc::new([latest(101), restore(instance(wallet()))]);
    let e = simulate_sep45_challenge(&authorized45().await, &r.rpc())
        .await
        .unwrap_err();
    assert!(e.is(SEP45_SIM_INVALID_RESTORATION));
}

#[tokio::test]
async fn rejects_unrelated_nonce_in_main_footprint() {
    let mut reply = success();
    reply["transactionData"] = json!(footprint(vec![], vec![nonce(user().address())]));
    let r = Rpc::new([latest(101), reply]);
    let e = simulate_sep45_challenge(&authorized45().await, &r.rpc())
        .await
        .unwrap_err();
    assert!(e.is(SEP45_SIM_UNSAFE_FOOTPRINT));
}

#[tokio::test]
async fn latest_ledger_transport_failure() {
    let r = Rpc::default();
    r.push(Err(http::TIMEOUT.failure()));
    let e = simulate_sep45_challenge(&authorized45().await, &r.rpc())
        .await
        .unwrap_err();
    assert!(e.is(SEP45_SIM_RPC_FAILED));
}

#[tokio::test]
async fn rejects_expired_before_simulate() {
    let r = Rpc::new([latest(106)]);
    let e = simulate_sep45_challenge(&authorized45().await, &r.rpc())
        .await
        .unwrap_err();
    assert!(e.is(SEP45_AUTH_EXPIRED));
    assert_eq!(r.called(), ["getLatestLedger"]);
}

#[tokio::test]
async fn rpc_transport_failure() {
    let r = Rpc::new([latest(103)]);
    r.push(Err(http::TIMEOUT.failure()));
    let e = simulate_sep45_challenge(&authorized45().await, &r.rpc())
        .await
        .unwrap_err();
    assert!(e.is(SEP45_SIM_RPC_FAILED));
}

#[tokio::test]
async fn enforcing_simulation_failure() {
    let r = Rpc::new([latest(103), json!({"error":"account rejected"})]);
    let e = simulate_sep45_challenge(&authorized45().await, &r.rpc())
        .await
        .unwrap_err();
    assert!(e.is(SEP45_SIM_ENFORCEMENT_FAILED));
}

#[tokio::test]
async fn malformed_simulation_response() {
    let r = Rpc::new([latest(103), json!({})]);
    let e = simulate_sep45_challenge(&authorized45().await, &r.rpc())
        .await
        .unwrap_err();
    assert!(e.is(SEP45_SIM_ENFORCEMENT_FAILED));
}

#[tokio::test]
async fn reversed_argument_map_is_sent_for_enforcement_without_resorting() -> Result<()> {
    let mut entries = pair();
    let mut list = values::parse_entries(&arg(fields()))?.to_vec();
    list.reverse();
    let reversed = ScVal::Map(Some(ScMap(list.try_into()?)));
    entries[0] = entry45(wallet_address(), reversed.clone());
    let challenge = verify_sep45_challenge(&encoded(entries), &input45())?;
    let r = Rpc::new([latest(100), latest(101), json!({"error":"unordered map"})]);
    let signed = via(&r)
        .authorize_challenge(&challenge, &empty_auth())
        .await?;
    let e = simulate_sep45_challenge(&signed, &r.rpc())
        .await
        .unwrap_err();
    assert!(e.is(SEP45_SIM_ENFORCEMENT_FAILED));
    let TransactionEnvelope::Tx(env) =
        wire::from_base64(r.params(2)["transaction"].as_str().unwrap())?
    else {
        unreachable!()
    };
    let OperationBody::InvokeHostFunction(op) = &env.tx.operations[0].body else {
        unreachable!()
    };
    let HostFunction::InvokeContract(args) = &op.host_function else {
        unreachable!()
    };
    assert_eq!(args.args[0], reversed);
    Ok(())
}
