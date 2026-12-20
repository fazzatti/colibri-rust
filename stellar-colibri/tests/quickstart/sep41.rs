use super::*;
use serde_json::json;
use stellar_colibri::SorobanValue;
use stellar_colibri::event::{EventMuxedId, sep41 as events};
use stellar_colibri::{DeployOptions, Sep41TokenContract, values};
const SEP41: &[u8] =
    include_bytes!("../../../verification/fixtures/contracts/sep41_token_contract.wasm");
async fn custom(c: &Client, owner: &LocalSigner) -> SetupResult<Sep41TokenContract> {
    let contract = deploy(
        c,
        owner,
        SEP41,
        DeployOptions::default().constructor(json!({"recipient":owner.public_key().to_string()})),
    )
    .await?;
    Ok(c.token(contract.id()?.clone()))
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn standardized_interface() -> TestResult {
    let c = client();
    let owner = funded(&c).await?;
    let recipient = funded(&c).await?;
    let spender = funded(&c).await?;
    let token = custom(&c, &owner).await?;
    assert_eq!(token.decimals().await?, 7);
    assert_eq!(token.name().await?, "Colibri SEP-41 Test Token");
    assert_eq!(token.symbol().await?, "CLB41");
    assert_eq!(token.balance(&owner.address()).await?, 1_000_000_000);
    let PublicKey::PublicKeyTypeEd25519(ed25519) = recipient.public_key().0;
    let mux = ScAddress::MuxedAccount(MuxedEd25519Account { ed25519, id: 42 });
    let transfer = token
        .transfer(&owner.address(), &mux, 100, signed(&owner))
        .await?;
    let payment = transfer
        .response
        .contract_events
        .iter()
        .flatten()
        .find_map(|event| events::TransferEvent::try_from_event(event))
        .expect("SEP-41 transfer event");
    assert_eq!(payment.from, owner.address());
    assert_eq!(payment.to, recipient.address());
    assert_eq!(payment.amount, 100);
    assert_eq!(payment.to_muxed_id, Some(EventMuxedId::Id(42)));
    let ledger = c.rpc().latest_ledger().await?.sequence + 100;
    token
        .approve(
            &owner.address(),
            &spender.address(),
            50,
            ledger,
            signed(&owner),
        )
        .await?;
    assert_eq!(
        token
            .allowance(&owner.address(), &spender.address())
            .await?,
        50
    );
    token
        .transfer_from(
            &spender.address(),
            &owner.address(),
            &recipient.address(),
            20,
            jointly(&owner, &spender),
        )
        .await?;
    assert_eq!(token.balance(&recipient.address()).await?, 120);
    assert_eq!(
        token
            .allowance(&owner.address(), &spender.address())
            .await?,
        30
    );
    token.burn(&owner.address(), 10, signed(&owner)).await?;
    token
        .burn_from(
            &spender.address(),
            &owner.address(),
            5,
            jointly(&owner, &spender),
        )
        .await?;
    assert_eq!(
        token
            .allowance(&owner.address(), &spender.address())
            .await?,
        25
    );
    assert_eq!(token.balance(&owner.address()).await?, 999_999_865);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn custom_extension() -> TestResult {
    let c = client();
    let owner = funded(&c).await?;
    let recipient = funded(&c).await?;
    let token = custom(&c, &owner).await?;
    let args = vec![
        ScVal::Address(recipient.address()),
        ScVal::from(25i128),
        values::string("invoice-42")?,
    ];
    let tx = token
        .contract()
        .invoke_raw("mint_with_reference", args, signed(&owner))
        .await?;
    let mint = tx
        .response
        .contract_events
        .iter()
        .flatten()
        .filter_map(|event| events::MintEvent::try_from_event(event))
        .find(|mint| mint.extensions().contains_key("reference"))
        .expect("SEP-41 mint event");
    assert_eq!(mint.amount, 25);
    assert_eq!(mint.to, recipient.address());
    let reference = mint.decode_extensions(|values| String::from_scval(&values["reference"]))?;
    assert_eq!(reference, "invoice-42");
    assert_eq!(token.balance(&recipient.address()).await?, 25);
    Ok(())
}
