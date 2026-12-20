use super::*;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use stellar_colibri::{ErrorCode, LedgerEntries, Result, RpcClient, rpc::RpcTransport};
fn sponsored(id: &AccountId, weight: u32) -> AccountEntry {
    let signer = Signer {
        key: user().signer_key(),
        weight,
    };
    AccountEntry {
        account_id: id.clone(),
        signers: vec![signer].try_into().unwrap(),
        ..Default::default()
    }
}
fn proxy() -> ChannelProxySigner {
    ChannelProxySigner::new(payer().public_key(), Arc::new(user()))
}
fn eligible() -> Value {
    batch([LedgerEntryData::Account(sponsored(
        &payer().public_key(),
        1,
    ))])
}
fn rejected() -> Value {
    json!({"status":"TRY_AGAIN_LATER"})
}

#[tokio::test]
async fn no_channels() {
    let err = client()
        .channel_accounts()
        .open(&channel(1), 0, false, cfg())
        .await
        .err()
        .unwrap();
    assert!(err.is(PLG_CHA_002))
}

#[test]
fn unexpected_cause() {
    let e = PLG_CHA_000.caused_by(GEN_000.error("unexpected"));
    assert!(std::error::Error::source(&e).is_some());
}

#[test]
fn signer_missing() {
    let missing = NativeAccount::new(user().public_key());
    let err = ChannelAccounts::plan(&missing, 1, true, cfg())
        .err()
        .unwrap();
    assert!(err.is(PLG_CHA_001));
    assert_eq!(err.data().unwrap()["argName"], "sponsor.signer");
}

#[test]
fn bounds_metadata() {
    let e = ChannelAccounts::plan(&channel(1), 16, false, cfg())
        .err()
        .unwrap();
    assert!(e.is(PLG_CHA_002));
    assert_eq!(
        e.data().unwrap(),
        &json!({"numberOfChannels":16,"min":1,"max":15})
    )
}

#[test]
fn constructor_by_code() {
    assert_eq!(ErrorCode::lookup("PLG_CHA_003"), Some(PLG_CHA_003))
}

#[tokio::test]
async fn plan_and_submit() {
    let rpc = Rpc::new([pending(), confirmed()]);
    let c = rpc.client();
    let account = channel(1);
    let opened = c
        .channel_accounts()
        .open(&account, 1, false, cfg())
        .await
        .unwrap();
    assert_eq!(opened.len(), 1);
    let signed: TransactionEnvelope =
        wire::from_base64(rpc.params(0)["transaction"].as_str().unwrap()).unwrap();
    assert_eq!(signer::signatures(&signed).len(), 2);
    assert_eq!(tx::operations(&signed).len(), 3);
    let OperationBody::CreateAccount(create) = &tx::operations(&signed)[1].body else {
        panic!()
    };
    assert_eq!(&create.destination, opened[0].address());
    assert_eq!(create.starting_balance, 0);
}

#[test]
fn authorize_sponsor() {
    let config = cfg().with_signers(Signers::default());
    let plan = ChannelAccounts::plan(&channel(1), 2, true, config).unwrap();
    assert_eq!(plan.input.operations.len(), 8);
    assert_eq!(plan.input.config.signers.envelopes.len(), 3);
    let OperationBody::SetOptions(v) = &plan.input.operations[2].body else {
        panic!()
    };
    assert_eq!(
        v.signer,
        Some(Signer {
            key: user().signer_key(),
            weight: 1
        })
    );
}

#[tokio::test]
async fn missing_close_provider() {
    let c = Rpc::new([eligible()]).client();
    let result = c
        .channel_accounts()
        .close(
            &NativeAccount::new(user().public_key()),
            &[channel(2)],
            cfg(),
        )
        .await
        .unwrap_err();
    assert!(result.is(ACC_NAT_004));
}

#[tokio::test]
async fn open_domain_error() {
    let c = Rpc::new([rejected()]).client();
    let e = c
        .channel_accounts()
        .open(&channel(1), 1, false, cfg())
        .await
        .err()
        .unwrap();
    assert!(e.is(STX_006))
}
struct Unexpected;
#[async_trait]
impl TransactionPlugin for Unexpected {
    fn id(&self) -> &str {
        "fault"
    }
    async fn input(&self, _: TransactionInput, _: &PipelineContext) -> Result<TransactionInput> {
        panic!("external plugin panicked")
    }
}

#[tokio::test]
async fn open_unexpected() {
    let accounts = ChannelAccounts {
        pipeline: client().classic_pipeline().with_plugin(Unexpected),
    };
    let e = accounts
        .open(&channel(1), 1, true, cfg())
        .await
        .err()
        .unwrap();
    assert!(e.is(PLG_CHA_000), "{e:?}")
}

#[tokio::test]
async fn empty_close() {
    let result = client()
        .channel_accounts()
        .close(&channel(1), &[], cfg())
        .await
        .unwrap();
    assert!(result.is_empty())
}

#[tokio::test]
async fn close_domain_error() {
    let rpc = Rpc::new([batch([account(payer().public_key(), 1)]), rejected()]);
    let err = rpc
        .client()
        .channel_accounts()
        .close(&channel(1), &[channel(2)], cfg())
        .await
        .unwrap_err();
    assert!(err.is(STX_006))
}

#[tokio::test]
async fn close_unexpected() {
    let c = Rpc::new([eligible()]).client();
    let accounts = ChannelAccounts {
        pipeline: c.classic_pipeline().with_plugin(Unexpected),
    };
    let err = accounts
        .close(&channel(1), &[channel(2)], cfg())
        .await
        .unwrap_err();
    assert!(err.is(PLG_CHA_000), "{err:?}")
}

#[derive(Clone, Default)]
struct Delay {
    active: Arc<AtomicUsize>,
    peak: Arc<AtomicUsize>,
}
#[async_trait]
impl RpcTransport for Delay {
    async fn request(&self, method: &str, params: Value) -> Result<Value> {
        assert_eq!(method, "getLedgerEntries");
        let key: LedgerKey = wire::from_base64(params["keys"][0].as_str().unwrap())?;
        let LedgerKey::Account(key) = key else {
            panic!()
        };
        let now = self.active.fetch_add(1, Ordering::SeqCst) + 1;
        self.peak.fetch_max(now, Ordering::SeqCst);
        if key.account_id == payer().public_key() {
            tokio::time::sleep(std::time::Duration::from_millis(8)).await
        } else {
            tokio::task::yield_now().await
        }
        self.active.fetch_sub(1, Ordering::SeqCst);
        Ok(batch([account(key.account_id, 1)]))
    }
}

#[tokio::test]
async fn bounded_ordered_signers() {
    let delay = Delay::default();
    let ledger = LedgerEntries::from_rpc(RpcClient::with_transport(delay.clone()));
    let original = channel(2);
    let signers = resolve_close_signers(
        &ledger,
        &channel(1),
        &[original.clone(), channel(3), channel(4)],
        2,
    )
    .await
    .unwrap();
    assert_eq!(delay.peak.load(Ordering::SeqCst), 2);
    assert!(Arc::ptr_eq(&original.shared_signer().unwrap(), &signers[0]));
    assert_eq!(signers[1].signer_key(), key(3).signer_key());
    assert_eq!(signers[2].signer_key(), key(4).signer_key());
}

#[tokio::test]
async fn sponsor_proxy() {
    let ledger = Rpc::new([eligible()]).client().ledger_entries();
    let signers = resolve_close_signers(&ledger, &channel(1), &[channel(2)], 1)
        .await
        .unwrap();
    assert_eq!(signers[0].signer_key(), user().signer_key());
    assert_eq!(signers[0].signing_account().unwrap(), payer().public_key());
}
struct EarlyFailure(AtomicUsize);
#[async_trait]
impl RpcTransport for EarlyFailure {
    async fn request(&self, _: &str, _: Value) -> Result<Value> {
        if self.0.fetch_add(1, Ordering::SeqCst) == 0 {
            std::future::pending::<()>().await
        }
        Err(GEN_000.error("second failed"))
    }
}

#[tokio::test]
async fn first_real_failure() {
    let ledger =
        LedgerEntries::from_rpc(RpcClient::with_transport(EarlyFailure(AtomicUsize::new(0))));
    let channels = [channel(2), channel(3)];
    let sponsor = channel(1);
    let request = resolve_close_signers(&ledger, &sponsor, &channels, 2);
    let err = tokio::time::timeout(std::time::Duration::from_secs(1), request)
        .await
        .unwrap()
        .err()
        .unwrap();
    assert_eq!(err.message, "second failed")
}

#[tokio::test]
async fn invalid_concurrency() {
    let err = client()
        .channel_accounts()
        .close_with_concurrency(&channel(1), &[], cfg(), 0)
        .await
        .unwrap_err();
    assert!(err.is(PLG_CHA_004));
    assert_eq!(err.data().unwrap()["concurrency"], 0)
}

#[tokio::test]
async fn invalid_lookup_concurrency() {
    let e = resolve_close_signers(&client().ledger_entries(), &channel(1), &[], 0)
        .await
        .err()
        .unwrap();
    assert!(e.is(PLG_CHA_004));
}

#[tokio::test]
async fn uses_client_rpc_override() {
    let rpc = Rpc::new([batch([])]);
    let c = rpc.client();
    let err = c
        .channel_accounts()
        .close(&channel(1), &[channel(2)], cfg())
        .await
        .unwrap_err();
    assert!(err.is(LDE_009));
    assert_eq!(rpc.called(), ["getLedgerEntries"])
}

#[test]
fn master_matches_account() {
    let plan = ChannelAccounts::plan(&channel(1), 15, true, cfg()).unwrap();
    assert_eq!(plan.channels.len(), MAX_CHANNELS_PER_TRANSACTION);
    assert_eq!(plan.input.operations.len(), 60);
    let master = plan.channels[0].signer().unwrap();
    assert_eq!(
        &master.signing_account().unwrap(),
        plan.channels[0].address()
    );
    assert_ne!(plan.channels[0].address(), plan.channels[1].address());
}

#[test]
fn positive_weight() {
    assert!(sponsor_can_sign(
        &sponsored(&payer().public_key(), 1),
        &user().public_key()
    ))
}

#[test]
fn zero_weight() {
    assert!(!sponsor_can_sign(
        &sponsored(&payer().public_key(), 0),
        &user().public_key()
    ))
}

#[test]
fn unrelated() {
    assert!(!sponsor_can_sign(
        &sponsored(&payer().public_key(), 1),
        &key(3).public_key()
    ))
}

#[test]
fn non_account_signer() {
    let signer = Signer {
        key: SignerKey::HashX(Uint256([0; 32])),
        weight: 1,
    };
    let account = AccountEntry {
        signers: vec![signer].try_into().unwrap(),
        ..Default::default()
    };
    assert!(!sponsor_can_sign(&account, &user().public_key()))
}

#[test]
fn scoped_signing() {
    let signer = proxy();
    assert!(signer.signs_for(&payer().address()));
    assert!(!signer.signs_for(&user().address()));
    assert_eq!(signer.signing_account().unwrap(), payer().public_key());
    assert_eq!(signer.signer_key(), user().signer_key());
    let bytes = signer.sign_bytes(b"example").unwrap();
    assert!(user().verify_signature(b"example", bytes))
}

#[tokio::test]
async fn scoped_envelope() {
    let c = client();
    let envelope = proxy()
        .sign_transaction(&tx(), c.passphrase())
        .await
        .unwrap();
    assert_eq!(envelope, signed());
}

#[tokio::test]
async fn proxy_auth() {
    let entry = SorobanAuthorizationEntry {
        credentials: SorobanCredentials::Address(SorobanAddressCredentials {
            address: payer().address(),
            nonce: 7,
            ..Default::default()
        }),
        ..Default::default()
    };
    let signed = proxy()
        .sign_auth_entry(&entry, 111, client().passphrase(), Some(&payer().address()))
        .await
        .unwrap();
    assert_ne!(signed, entry);
}

#[tokio::test]
async fn existing_signature() {
    let c = client();
    let tx = signed();
    assert_eq!(
        proxy().sign_transaction(&tx, c.passphrase()).await.unwrap(),
        tx
    );
}

#[tokio::test]
async fn matching_hint_alone_is_not_authority() {
    let c = client();
    let malformed = DecoratedSignature {
        hint: signer::hint(&user().public_key()),
        signature: Default::default(),
    };
    let envelope = signer::append_signature(&tx(), malformed).unwrap();
    let out = proxy()
        .sign_transaction(&envelope, c.passphrase())
        .await
        .unwrap();
    assert_eq!(signer::signatures(&out).len(), 2);
}

#[tokio::test]
async fn invalid_hash_input() {
    let envelope = support::deep_envelope();
    assert!(
        proxy()
            .sign_transaction(&envelope, "network")
            .await
            .is_err()
    );
}

#[tokio::test]
async fn close_batches() {
    let channels = (2..18).map(channel).collect::<Vec<_>>();
    let rpc = Rpc::default();
    for c in &channels[..15] {
        rpc.push(Ok(batch([account(c.address().clone(), 9)])))
    }
    rpc.push(Ok(pending()));
    rpc.push(Ok(confirmed()));
    rpc.push(Ok(batch([account(channels[15].address().clone(), 9)])));
    rpc.push(Ok(batch([account(user().public_key(), 8)])));
    rpc.push(Ok(pending()));
    rpc.push(Ok(confirmed()));
    let receipts = rpc
        .client()
        .channel_accounts()
        .close(&channel(1), &channels, cfg())
        .await
        .unwrap();
    assert_eq!(receipts.len(), 2);
    let a: TransactionEnvelope =
        wire::from_base64(rpc.params(15)["transaction"].as_str().unwrap()).unwrap();
    let b: TransactionEnvelope =
        wire::from_base64(rpc.params(19)["transaction"].as_str().unwrap()).unwrap();
    assert_eq!(tx::operations(&a).len(), 15);
    assert_eq!(tx::operations(&b).len(), 1);
    assert_eq!(
        tx::operations(&b)[0].source_account,
        Some(channels[15].address().clone().into())
    )
}

#[test]
fn channels_default_to_the_network_client() {
    let network = NetworkConfig::testnet();
    let client = Client::new(network.clone()).unwrap();
    let channels = client.channel_accounts();
    assert_eq!(channels.pipeline.id(), CLASSIC_TRANSACTION_PIPELINE_ID);
    assert_eq!(channels.pipeline.client().network(), &network);
}

#[tokio::test]
async fn channel_pipeline_preserves_the_rpc_override() {
    let custom = Rpc::new([json!({"sequence":123})]);
    let pipeline = custom.client().channel_accounts().pipeline;
    let result = pipeline.client().rpc().latest_ledger().await.unwrap();
    assert_eq!(result.sequence, 123);
    assert_eq!(custom.called(), ["getLatestLedger"]);
}
