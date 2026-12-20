use super::*;
use stellar_colibri::{
    asset::change_trust_asset, signer::signatures, strkey::muxed_account, wrap_sponsorship,
};
fn reserves(entry: &AccountEntry) -> &AccountEntryExtensionV2 {
    let AccountEntryExt::V1(ext) = &entry.ext else {
        panic!()
    };
    let AccountEntryExtensionV1Ext::V2(v2) = &ext.ext else {
        panic!()
    };
    v2
}
fn account(holder: &LocalSigner) -> Operation {
    op(OperationBody::CreateAccount(CreateAccountOp {
        destination: holder.public_key(),
        starting_balance: 0,
    }))
}
fn subentries(asset: &Asset, holder: &LocalSigner, add: bool) -> [Operation; 2] {
    let source = Some(holder.public_key().into());
    let trust = Operation {
        source_account: source.clone(),
        body: OperationBody::ChangeTrust(ChangeTrustOp {
            line: change_trust_asset(asset),
            limit: if add { i64::MAX } else { 0 },
        }),
    };
    let data = Operation {
        source_account: source,
        body: OperationBody::ManageData(ManageDataOp {
            data_name: String64("sponsored".try_into().unwrap()),
            data_value: add.then(|| DataValue(b"value".as_slice().try_into().unwrap())),
        }),
    };
    [trust, data]
}
async fn new_account(c: &Client, sponsor: &LocalSigner) -> SetupResult<LocalSigner> {
    let holder = LocalSigner::generate_random();
    let ops = wrap_sponsorship(
        sponsor.public_key(),
        holder.public_key(),
        [account(&holder)],
    );
    c.classic(jointly(sponsor, &holder).operations(ops)).await?;
    Ok(holder)
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn zero_balance_account() -> TestResult {
    let c = client();
    let sponsor = funded(&c).await?;
    let holder = LocalSigner::generate_random();
    let ops = wrap_sponsorship(
        sponsor.public_key(),
        holder.public_key(),
        [account(&holder)],
    );
    let result = c
        .classic(jointly(&sponsor, &holder).operations(ops))
        .await?;
    let tx = &result.submission.response.envelope_xdr;
    assert_eq!(
        tx::operation_types(tx),
        [
            OperationType::BeginSponsoringFutureReserves,
            OperationType::CreateAccount,
            OperationType::EndSponsoringFutureReserves
        ]
    );
    assert_eq!(signatures(tx).len(), 2);
    assert_eq!(tx::total_fee(tx), 300);
    assert_eq!(result.fee_charged, 300);
    let ledger = c.ledger_entries();
    let created = ledger.account(&holder.public_key()).await?;
    assert_eq!(created.balance, 0);
    assert_eq!(reserves(&created).num_sponsored, 2);
    assert_eq!(
        reserves(&ledger.account(&sponsor.public_key()).await?.value).num_sponsoring,
        2
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn muxed_sponsor() -> TestResult {
    let c = client();
    let sponsor = funded(&c).await?;
    let holder = new_account(&c, &sponsor).await?;
    let asset = issued(&c, &sponsor);
    let mux = muxed_account(&sponsor.public_key(), 33);
    let ops = wrap_sponsorship(
        mux.clone(),
        holder.public_key(),
        subentries(asset.asset(), &holder, true),
    );
    let receipt = c
        .classic(jointly(&sponsor, &holder).operations(ops))
        .await?;
    assert_eq!(receipt.operations.len(), 4);
    assert_eq!(
        tx::operations(&receipt.submission.response.envelope_xdr)[0].source_account,
        Some(mux)
    );
    let ledger = c.ledger_entries();
    let created = ledger.account(&holder.public_key()).await?;
    assert_eq!(created.balance, 0);
    assert_eq!(reserves(&created).num_sponsored, 4);
    assert_eq!(
        reserves(&ledger.account(&sponsor.public_key()).await?.value).num_sponsoring,
        4
    );
    assert_eq!(
        asset
            .get_trustline(&holder.public_key())
            .await?
            .unwrap()
            .balance,
        0
    );
    assert_eq!(
        ledger
            .data(&holder.public_key(), "sponsored")
            .await?
            .data_value
            .0
            .as_slice(),
        b"value"
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn sponsor_only_rejected() -> TestResult {
    let c = client();
    let sponsor = funded(&c).await?;
    let holder = new_account(&c, &sponsor).await?;
    let payload = Operation {
        source_account: Some(holder.public_key().into()),
        ..data("ineligible")
    };
    let ops = wrap_sponsorship(sponsor.public_key(), holder.public_key(), [payload]);
    assert!(c.classic(signed(&sponsor).operations(ops)).await.is_err());
    let ledger = c.ledger_entries();
    assert_eq!(
        reserves(&ledger.account(&holder.public_key()).await?.value).num_sponsored,
        2
    );
    assert!(
        ledger
            .get(keys::data(&holder.public_key(), "ineligible")?)
            .await?
            .is_none()
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn removal_releases_reserves() -> TestResult {
    let c = client();
    let sponsor = funded(&c).await?;
    let holder = new_account(&c, &sponsor).await?;
    let asset = issued(&c, &sponsor);
    let ops = wrap_sponsorship(
        sponsor.public_key(),
        holder.public_key(),
        subentries(asset.asset(), &holder, true),
    );
    c.classic(jointly(&sponsor, &holder).operations(ops))
        .await?;
    c.classic(jointly(&sponsor, &holder).operations(subentries(asset.asset(), &holder, false)))
        .await?;
    let ledger = c.ledger_entries();
    assert_eq!(
        reserves(&ledger.account(&holder.public_key()).await?.value).num_sponsored,
        2
    );
    assert_eq!(
        reserves(&ledger.account(&sponsor.public_key()).await?.value).num_sponsoring,
        2
    );
    assert!(asset.get_trustline(&holder.public_key()).await?.is_none());
    assert!(
        ledger
            .get(keys::data(&holder.public_key(), "sponsored")?)
            .await?
            .is_none()
    );
    Ok(())
}
