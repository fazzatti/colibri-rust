use super::*;
use TokenMethod::*;

#[test]
fn binding() {
    let token = token();
    assert_eq!(token.contract().id().unwrap(), &id());
    assert_eq!(*token.id(), id())
}

#[tokio::test]
async fn read_allowance() {
    let rpc = Rpc::new([sim(1234i128.into())]);
    let t = rpc.client().token(id());
    assert_eq!(
        t.allowance(&user().address(), &issuer().address())
            .await
            .unwrap(),
        1234
    );
    let call = called(&rpc, 0);
    assert_eq!(call.contract_address, ScAddress::Contract(id()));
    assert_eq!(call.function_name, "allowance".try_into().unwrap());
    assert_eq!(
        call.args.as_slice(),
        &[user_val(), ScVal::Address(issuer().address())]
    );
}

#[tokio::test]
async fn read_zero_balance() {
    let rpc = Rpc::new([sim(0i128.into())]);
    assert_eq!(
        rpc.client()
            .token(id())
            .balance(&user().address())
            .await
            .unwrap(),
        0
    );
    assert_eq!(called(&rpc, 0).args.as_slice(), &[user_val()]);
}

#[tokio::test]
async fn missing_required_read() {
    let t = Rpc::new([no_return()]).client().token(id());
    let err = t.balance(&user().address()).await.unwrap_err();
    assert!(err.is(SEP41_TOKEN_001));
    assert_eq!(err.message, "Missing SEP-41 return value");
    assert_eq!(err.data().unwrap(), &json!({"functionName":"balance"}));
    assert!(err.details.as_ref().unwrap().contains("'balance'"));
}

#[tokio::test]
async fn caches_descriptors_independently() {
    let rpc = Rpc::new([sim(strval("Token")), sim(strval("CLB")), sim(ScVal::U32(7))]);
    let mut token = rpc.client().token(id());
    assert_eq!(token.read_pipe().id(), "ReadFromContractPipeline");
    assert_eq!(token.invoke_pipe().id(), "InvokeContractPipeline");
    assert_eq!(token.name().await.unwrap(), "Token");
    assert_eq!(token.name().await.unwrap(), "Token");
    assert_eq!(token.symbol().await.unwrap(), "CLB");
    assert_eq!(token.symbol().await.unwrap(), "CLB");
    assert_eq!(token.decimals().await.unwrap(), 7);
    assert_eq!(token.decimals().await.unwrap(), 7);
    assert_eq!(rpc.called().len(), 3);
    token.clear_cache().await;
    rpc.push(Ok(sim(strval("Next"))));
    assert_eq!(token.name().await.unwrap(), "Next");
}

#[tokio::test]
async fn disable_cache() {
    let rpc = Rpc::new([sim(strval("a")), sim(strval("b"))]);
    let t = rpc
        .client()
        .token(id())
        .with_cache(MemoizePolicy::disabled());
    assert_eq!(t.symbol().await.unwrap(), "a");
    assert_eq!(t.symbol().await.unwrap(), "b");
}

#[tokio::test]
async fn approve_with_authorization_options() {
    let rpc = invoke(ScVal::Void);
    let token = rpc.client().token(id());
    let s = token
        .approve(
            &user().address(),
            &ScAddress::Account(other()),
            10,
            111,
            cfg().with_authorizations(VecM::default()),
        )
        .await
        .unwrap();
    assert_eq!(s.return_value, Some(ScVal::Void));
    let call = called(&rpc, 0);
    assert_eq!(call.function_name, "approve".try_into().unwrap());
    assert_eq!(
        call.args.as_slice(),
        &[user_val(), other_val(), 10i128.into(), ScVal::U32(111)]
    );
}

#[tokio::test]
async fn transfer_from() {
    let rpc = invoke(ScVal::Void);
    rpc.client()
        .token(id())
        .transfer_from(
            &user().address(),
            &ScAddress::Account(other()),
            &issuer().address(),
            12,
            cfg(),
        )
        .await
        .unwrap();
    let call = called(&rpc, 0);
    assert_eq!(call.function_name, "transfer_from".try_into().unwrap());
    assert_eq!(
        call.args.as_slice(),
        &[
            user_val(),
            other_val(),
            ScVal::Address(issuer().address()),
            12i128.into()
        ]
    );
}

#[tokio::test]
async fn burn() {
    let rpc = invoke(ScVal::Void);
    rpc.client()
        .token(id())
        .burn(&user().address(), 5, cfg())
        .await
        .unwrap();
    let call = called(&rpc, 0);
    assert_eq!(call.function_name, "burn".try_into().unwrap());
    assert_eq!(call.args.as_slice(), &[user_val(), 5i128.into()]);
}

#[tokio::test]
async fn burn_from() {
    let rpc = invoke(ScVal::Void);
    rpc.client()
        .token(id())
        .burn_from(&user().address(), &ScAddress::Account(other()), 6, cfg())
        .await
        .unwrap();
    let call = called(&rpc, 0);
    assert_eq!(call.function_name, "burn_from".try_into().unwrap());
    assert_eq!(
        call.args.as_slice(),
        &[user_val(), other_val(), 6i128.into()]
    );
}

#[tokio::test]
async fn transfer_to_muxed() {
    let rpc = invoke(ScVal::Void);
    rpc.client()
        .token(id())
        .transfer(&user().address(), &muxed(), 43, cfg())
        .await
        .unwrap();
    let call = called(&rpc, 0);
    assert_eq!(call.function_name, "transfer".try_into().unwrap());
    assert_eq!(
        call.args.as_slice(),
        &[user_val(), ScVal::Address(muxed()), 43i128.into()]
    );
}

#[tokio::test]
async fn allowance_owner() {
    assert!(
        token()
            .allowance(&muxed(), &user().address())
            .await
            .unwrap_err()
            .is(SEP41_TOKEN_002)
    )
}

#[tokio::test]
async fn allowance_spender() {
    assert!(
        token()
            .allowance(&user().address(), &muxed())
            .await
            .unwrap_err()
            .is(SEP41_TOKEN_003)
    )
}

#[tokio::test]
async fn approve_owner() {
    assert!(
        token()
            .approve(&muxed(), &user().address(), 1, 2, cfg())
            .await
            .unwrap_err()
            .is(SEP41_TOKEN_004)
    )
}

#[tokio::test]
async fn approve_spender() {
    assert!(
        token()
            .approve(&user().address(), &muxed(), 1, 2, cfg())
            .await
            .unwrap_err()
            .is(SEP41_TOKEN_005)
    )
}

#[test]
fn approve_amount() {
    assert!(
        token()
            .call(
                Approve,
                vec![user_val(), other_val(), ScVal::U32(1), ScVal::U32(2)]
            )
            .unwrap_err()
            .is(SEP41_TOKEN_006)
    )
}

#[test]
fn approve_live_until() {
    assert!(
        token()
            .call(
                Approve,
                vec![user_val(), other_val(), 1i128.into(), ScVal::I32(-1)]
            )
            .unwrap_err()
            .is(SEP41_TOKEN_007)
    )
}

#[tokio::test]
async fn balance_account() {
    assert!(
        token()
            .balance(&muxed())
            .await
            .unwrap_err()
            .is(SEP41_TOKEN_008)
    )
}

#[test]
fn transfer_from_account() {
    assert!(
        token()
            .call(Transfer, vec![ScVal::Void, user_val(), 1i128.into()])
            .unwrap_err()
            .is(SEP41_TOKEN_009)
    )
}

#[test]
fn transfer_destination() {
    assert!(
        token()
            .call(Transfer, vec![user_val(), ScVal::Void, 1i128.into()])
            .unwrap_err()
            .is(SEP41_TOKEN_010)
    )
}

#[test]
fn transfer_amount() {
    assert!(
        token()
            .call(Transfer, vec![user_val(), other_val(), ScVal::U32(5)])
            .unwrap_err()
            .is(SEP41_TOKEN_011)
    )
}

#[test]
fn transfer_from_spender() {
    assert!(
        token()
            .call(
                TransferFrom,
                vec![ScVal::Void, user_val(), other_val(), 1i128.into()]
            )
            .unwrap_err()
            .is(SEP41_TOKEN_012)
    )
}

#[test]
fn transfer_from_owner() {
    assert!(
        token()
            .call(
                TransferFrom,
                vec![user_val(), ScVal::Void, other_val(), 1i128.into()]
            )
            .unwrap_err()
            .is(SEP41_TOKEN_013)
    )
}

#[test]
fn transfer_from_destination() {
    assert!(
        token()
            .call(
                TransferFrom,
                vec![
                    user_val(),
                    user_val(),
                    ScVal::Address(muxed()),
                    1i128.into()
                ]
            )
            .unwrap_err()
            .is(SEP41_TOKEN_014)
    )
}

#[test]
fn transfer_from_amount() {
    assert!(
        token()
            .call(
                TransferFrom,
                vec![user_val(), user_val(), other_val(), ScVal::Void]
            )
            .unwrap_err()
            .is(SEP41_TOKEN_015)
    )
}

#[test]
fn burn_owner() {
    assert!(
        token()
            .call(Burn, vec![ScVal::Void, 1i128.into()])
            .unwrap_err()
            .is(SEP41_TOKEN_016)
    )
}

#[test]
fn burn_amount() {
    assert!(
        token()
            .call(Burn, vec![user_val(), ScVal::U64(4)])
            .unwrap_err()
            .is(SEP41_TOKEN_017)
    )
}

#[test]
fn burn_from_spender() {
    assert!(
        token()
            .call(BurnFrom, vec![ScVal::Void, other_val(), 1i128.into()])
            .unwrap_err()
            .is(SEP41_TOKEN_018)
    )
}

#[test]
fn burn_from_owner() {
    assert!(
        token()
            .call(BurnFrom, vec![user_val(), ScVal::Void, 1i128.into()])
            .unwrap_err()
            .is(SEP41_TOKEN_019)
    )
}

#[test]
fn burn_from_amount() {
    assert!(
        token()
            .call(BurnFrom, vec![user_val(), other_val(), ScVal::I32(7)])
            .unwrap_err()
            .is(SEP41_TOKEN_020)
    )
}

#[test]
fn preserve_false() {
    assert!(!decode_token_value::<bool>(Ok(ScVal::Bool(false)), "authorized", SAC_004).unwrap())
}

#[test]
fn preserve_empty() {
    assert_eq!(
        decode_token_value::<String>(Ok(strval("")), "name", SAC_004).unwrap(),
        ""
    )
}

#[test]
fn preserve_max() {
    assert_eq!(
        decode_token_value::<i128>(Ok(i128::MAX.into()), "balance", SAC_004).unwrap(),
        i128::MAX
    )
}

#[tokio::test]
async fn token_namespace() {
    let t = Rpc::new([no_return()]).client().token(id());
    assert!(t.name().await.unwrap_err().is(SEP41_TOKEN_001))
}

#[tokio::test]
async fn sac_namespace() {
    let t = Rpc::new([no_return()])
        .client()
        .native_xlm()
        .to_contract()
        .unwrap();
    assert!(t.name().await.unwrap_err().is(SAC_004))
}

#[test]
fn symbol_call() {
    assert_eq!(
        token().call(Symbol, vec![]).unwrap().function,
        "symbol".try_into().unwrap()
    )
}

#[test]
fn decimals_call() {
    assert_eq!(
        token().call(Decimals, vec![]).unwrap().function,
        "decimals".try_into().unwrap()
    )
}

#[test]
fn name_call() {
    assert_eq!(
        token().call(Name, vec![]).unwrap().function,
        "name".try_into().unwrap()
    )
}

#[test]
fn wrong_arity() {
    assert!(token().call(Burn, vec![]).is_err())
}

#[test]
fn invalid_owner_retains_address_metadata() {
    let address = muxed();
    let invalid = ScVal::Address(address);
    let err = token()
        .call(Allowance, vec![invalid.clone(), user_val()])
        .unwrap_err();
    assert!(err.is(SEP41_TOKEN_002));
    assert_eq!(err.message, "Failed to encode SEP-41 allowance argument");
    assert_eq!(
        err.data().unwrap(),
        &json!({"functionName":"allowance","argumentName":"from","stellarType":"address","value":invalid})
    );
    assert!(std::error::Error::source(&err).is_some());
}

#[test]
fn bad_expiry_keeps_camel_case_field_and_ledger_type() {
    let err = token()
        .call(
            Approve,
            vec![user_val(), other_val(), 1_i128.into(), ScVal::I32(-1)],
        )
        .unwrap_err();
    assert!(err.is(SEP41_TOKEN_007));
    assert_eq!(
        err.data().unwrap(),
        &json!({"functionName":"approve","argumentName":"liveUntilLedger","stellarType":"u32","value":ScVal::I32(-1)})
    );
    assert!(err.details.as_ref().unwrap().contains("liveUntilLedger"));
}

#[test]
fn amount_error_identifies_method_and_argument() {
    let err = token()
        .call(
            TransferFrom,
            vec![other_val(), user_val(), other_val(), ScVal::U32(43)],
        )
        .unwrap_err();
    assert!(err.is(SEP41_TOKEN_015));
    assert_eq!(
        err.data().unwrap(),
        &json!({"functionName":"transfer_from","argumentName":"amount","stellarType":"i128","value":ScVal::U32(43)})
    );
}
