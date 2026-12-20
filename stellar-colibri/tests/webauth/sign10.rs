use super::*;
use std::sync::{
    Mutex,
    atomic::{AtomicU64, Ordering},
};
type Hook = Box<dyn Fn(&TransactionEnvelope, &str) -> Result<TransactionEnvelope> + Send + Sync>;
struct Wallet {
    key: Result<SignerKey>,
    callback: Hook,
}
impl Wallet {
    fn new(
        key: &LocalSigner,
        callback: impl Fn(&TransactionEnvelope, &str) -> Result<TransactionEnvelope>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        Self {
            key: Ok(key.signer_key()),
            callback: Box::new(callback),
        }
    }
}
impl Targeted for Wallet {
    fn signs_for(&self, _: &ScAddress) -> bool {
        true
    }
}
#[async_trait]
impl EnvelopeSigner for Wallet {
    fn signer_key(&self) -> SignerKey {
        self.key.clone().unwrap()
    }
    fn try_signer_key(&self) -> Result<SignerKey> {
        self.key.clone()
    }
    async fn sign_transaction(
        &self,
        tx: &TransactionEnvelope,
        pass: &str,
    ) -> Result<TransactionEnvelope> {
        tokio::task::yield_now().await;
        (self.callback)(tx, pass)
    }
}
fn v1(tx: &TransactionEnvelope) -> TransactionV1Envelope {
    let TransactionEnvelope::Tx(body) = tx else {
        unreachable!()
    };
    body.clone()
}
fn client() -> Sep10Client {
    client10(&Http::default())
}
fn clocked(now: &Arc<AtomicU64>) -> Sep10Client {
    let n = now.clone();
    let mut o = options(&Http::default());
    o.clock = Arc::new(move || n.load(Ordering::SeqCst));
    Sep10Client::new(&config(), o).unwrap()
}

#[tokio::test]
async fn preserves_prior_signatures_and_domain_order() {
    let log = Arc::new(Mutex::new(vec![]));
    let first = log.clone();
    let last = log.clone();
    let local = LocalSigner::from_seed([10; 32]);
    let third = LocalSigner::from_seed([15; 32]);
    let extra = Wallet::new(&third, move |tx, pass| {
        first.lock().unwrap().push(signer::signatures(tx).len());
        let mut out = v1(&LocalSigner::from_seed([15; 32]).sign_envelope(tx, pass)?);
        let mut signatures = out.signatures.into_vec();
        signatures.reverse();
        out.signatures = signatures.try_into()?;
        Ok(TransactionEnvelope::Tx(out))
    });
    let domain = Wallet::new(&domain_signer(), move |tx, pass| {
        last.lock().unwrap().push(signer::signatures(tx).len());
        domain_signer().sign_envelope(tx, pass)
    });
    let user = user();
    let credentials = Sep10Credentials::new(&user)
        .with_signer(&local)
        .with_signer(&extra)
        .with_domain_signer(&domain);
    let original = domain_challenge();
    let signed = client()
        .sign_challenge(&original, &credentials)
        .await
        .unwrap();
    assert_eq!(*log.lock().unwrap(), [3, 4]);
    assert_eq!(signer::signatures(original.transaction()).len(), 1);
    assert_eq!(signer::signatures(signed.transaction()).len(), 5);
    assert_eq!(signed.original().to_xdr(), original.to_xdr());
    let digest = signer::transaction_hash(signed.transaction(), TESTNET).unwrap();
    assert!(
        [server(), user, local, third, domain_signer()]
            .iter()
            .all(|key| signer::signatures(signed.transaction())
                .iter()
                .any(|sig| signer::verify_decorated(&key.signer_key(), &digest, sig)))
    );
}

#[tokio::test]
async fn wrong_domain_rejected_before_prompt() {
    let w = Wallet::new(&user(), |_, _| panic!("unnecessary prompt"));
    let e = client()
        .sign_challenge(
            &domain_challenge(),
            &Sep10Credentials::new(&w).with_domain_signer(&w),
        )
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP10_CHAL_CLIENT_DOMAIN_SIGNING_KEY))
}

#[tokio::test]
async fn hashx_identity_not_valid() {
    let w = Wallet::new(&user(), |_, _| panic!("should not prompt"));
    let hash = Wallet {
        key: Ok(SignerKey::HashX(Uint256([1; 32]))),
        callback: Box::new(|_, _| panic!()),
    };
    let e = client()
        .sign_challenge(&pending10(), &Sep10Credentials::new(&w).with_signer(&hash))
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP10_SIGNING_FAILED))
}

#[tokio::test]
async fn domain_not_ed25519() {
    let hash = Wallet {
        key: Ok(SignerKey::HashX(Uint256([1; 32]))),
        callback: Box::new(|_, _| panic!()),
    };
    let e = client()
        .sign_challenge(
            &domain_challenge(),
            &Sep10Credentials::new(&user()).with_domain_signer(&hash),
        )
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP10_SIGNING_FAILED))
}

#[tokio::test]
async fn failed_key_lookup() {
    let w = Wallet {
        key: Err(RPC_002.failure()),
        callback: Box::new(|_, _| panic!()),
    };
    let e = sign_sep10_transaction(pending10().transaction(), TESTNET, &w)
        .await
        .unwrap_err();
    assert!(e.is(SEP10_SIGNING_FAILED))
}

#[tokio::test]
async fn different_transaction() {
    let w = Wallet::new(&user(), |t, p| {
        let mut changed = v1(t);
        changed.tx.fee += 1;
        user().sign_envelope(&TransactionEnvelope::Tx(changed), p)
    });
    let original = pending10();
    let e = client()
        .sign_challenge(&original, &Sep10Credentials::new(&w))
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP10_SIGNING_FAILED));
    assert_eq!(original.to_xdr(), wire10())
}

#[tokio::test]
async fn switched_type() {
    let w = Wallet::new(&user(), |t, p| {
        user().sign_envelope(
            &stellar_colibri::wrap_fee_bump(t, user().public_key(), 1000)?,
            p,
        )
    });
    let e = client()
        .sign_challenge(&pending10(), &Sep10Credentials::new(&w))
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP10_SIGNING_FAILED));
    assert!(e.message.contains("changed"))
}

#[tokio::test]
async fn removed_signature() {
    let w = Wallet::new(&user(), |t, p| user().sign_envelope(&envelope(v1(t).tx), p));
    let e = client()
        .sign_challenge(&pending10(), &Sep10Credentials::new(&w))
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP10_SIGNING_FAILED));
    assert!(e.message.contains("removed"))
}

#[tokio::test]
async fn modified_signature() {
    let w = Wallet::new(&user(), |t, p| {
        let mut body = v1(t);
        body.signatures.iter_mut().next().unwrap().signature =
            Signature([0; 64].as_slice().try_into()?);
        user().sign_envelope(&TransactionEnvelope::Tx(body), p)
    });
    let e = client()
        .sign_challenge(&pending10(), &Sep10Credentials::new(&w))
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP10_SIGNING_FAILED));
    assert!(e.message.contains("changed"))
}

#[tokio::test]
async fn no_signature() {
    let w = Wallet::new(&user(), |tx, _| Ok(tx.clone()));
    let e = client()
        .sign_challenge(&pending10(), &Sep10Credentials::new(&w))
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP10_SIGNING_FAILED))
}

#[tokio::test]
async fn different_signer() {
    let w = Wallet::new(&user(), |tx, p| server().sign_envelope(tx, p));
    let e = client()
        .sign_challenge(&pending10(), &Sep10Credentials::new(&w))
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP10_SIGNING_FAILED))
}

#[tokio::test]
async fn invalid_signature_matching_hint() {
    let w = Wallet::new(&user(), |tx, _| {
        signer::append_signature(
            tx,
            DecoratedSignature {
                hint: signer::hint(&user().public_key()),
                signature: Signature([0; 64].as_slice().try_into()?),
            },
        )
    });
    let e = client()
        .sign_challenge(&pending10(), &Sep10Credentials::new(&w))
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP10_SIGNING_FAILED))
}

#[tokio::test]
async fn wrong_hint() {
    let w = Wallet::new(&user(), |t, p| {
        let mut signed = v1(&user().sign_envelope(t, p)?);
        signed.signatures.iter_mut().last().unwrap().hint = SignatureHint([0; 4]);
        Ok(TransactionEnvelope::Tx(signed))
    });
    let e = client()
        .sign_challenge(&pending10(), &Sep10Credentials::new(&w))
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP10_SIGNING_FAILED))
}

#[tokio::test]
async fn wrong_network() {
    let w = Wallet::new(&user(), |t, _| user().sign_envelope(t, "other"));
    let e = client()
        .sign_challenge(&pending10(), &Sep10Credentials::new(&w))
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP10_SIGNING_FAILED))
}

#[tokio::test]
async fn body_snapshot_not_replaced() {
    let w = Wallet::new(&user(), |t, p| {
        let mut copy = v1(t);
        copy.tx.memo = Memo::Id(7);
        copy.signatures = Default::default();
        user().sign_envelope(&TransactionEnvelope::Tx(copy), p)
    });
    let proof = pending10();
    let before = proof.transaction().clone();
    assert!(
        client()
            .sign_challenge(&proof, &Sep10Credentials::new(&w))
            .await
            .is_err()
    );
    assert_eq!(proof.transaction(), &before)
}

#[tokio::test]
async fn signer_rejection_preserved() {
    let h = Http::new([offered10()]);
    let w = Wallet::new(&user(), |_, _| Err(GEN_000.error("wallet declined")));
    let e = client10(&h)
        .authenticate(&input().request, &Sep10Credentials::new(&w))
        .await
        .unwrap_err();
    assert!(e.is(SEP10_SIGNING_FAILED));
    assert!(
        std::error::Error::source(&e)
            .unwrap()
            .to_string()
            .contains("wallet declined")
    );
    assert_eq!(h.calls.lock().unwrap().len(), 1)
}

#[tokio::test]
async fn known_failure_in_wallet() {
    let w = Wallet::new(&user(), |_, _| {
        Err(SEP10_SIGNING_FAILED.error("already identified"))
    });
    let e = client()
        .sign_challenge(&pending10(), &Sep10Credentials::new(&w))
        .await
        .err()
        .unwrap();
    assert_eq!(e.message, "already identified")
}

#[tokio::test]
async fn never_prompt_for_invalid_challenge() {
    let h = Http::new([response(
        json!({"transaction":challenge(Transaction{seq_num:SequenceNumber(7),..ordinary()})}),
    )]);
    let w = Wallet::new(&user(), |_, _| panic!("no prompt"));
    let e = client10(&h)
        .authenticate(&input().request, &Sep10Credentials::new(&w))
        .await
        .unwrap_err();
    assert!(e.is(SEP10_CHAL_INVALID_SEQUENCE))
}

#[tokio::test]
async fn expires_before_approval() {
    let clock = Arc::new(AtomicU64::new(111));
    let w = Wallet::new(&user(), |_, _| panic!());
    let e = clocked(&clock)
        .sign_challenge(&pending10(), &Sep10Credentials::new(&w))
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP10_CHAL_EXPIRED))
}

#[tokio::test]
async fn expires_after_approval() {
    let clock = Arc::new(AtomicU64::new(100));
    let trigger = clock.clone();
    let w = Wallet::new(&user(), move |t, p| {
        trigger.store(111, Ordering::SeqCst);
        user().sign_envelope(t, p)
    });
    let e = clocked(&clock)
        .sign_challenge(&pending10(), &Sep10Credentials::new(&w))
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP10_CHAL_EXPIRED))
}

#[tokio::test]
async fn expires_before_exchange() {
    let clock = Arc::new(AtomicU64::new(100));
    let client = clocked(&clock);
    let signed = client
        .sign_challenge(&pending10(), &Sep10Credentials::new(&user()))
        .await
        .unwrap();
    clock.store(111, Ordering::SeqCst);
    let e = client.submit_challenge(&signed).await.unwrap_err();
    assert!(e.is(SEP10_CHAL_EXPIRED))
}

#[tokio::test]
async fn cancelled_before_fetch() {
    let auth = client();
    let signer = user();
    let options = Sep10Credentials::new(&signer);
    options.signal.cancel();
    let e = auth
        .authenticate(&input().request, &options)
        .await
        .unwrap_err();
    assert_eq!(e.data().unwrap()["cancelled"], true)
}

#[tokio::test]
async fn cancelled_before_approval() {
    let signer = user();
    let options = Sep10Credentials::new(&signer);
    options.signal.cancel();
    let e = client()
        .sign_challenge(&pending10(), &options)
        .await
        .err()
        .unwrap();
    assert_eq!(e.data().unwrap()["cancelled"], true)
}

#[tokio::test]
async fn cancelled_after_approval() {
    let cancel = CancellationToken::new();
    let trigger = cancel.clone();
    let w = Wallet::new(&user(), move |t, p| {
        trigger.cancel();
        user().sign_envelope(t, p)
    });
    let other = Wallet::new(&server(), |_, _| panic!("no further approval"));
    let mut credentials = Sep10Credentials::new(&w).with_signer(&other);
    credentials.signal = cancel;
    let h = Http::new([offered10()]);
    let e = client10(&h)
        .authenticate(&input().request, &credentials)
        .await
        .unwrap_err();
    assert_eq!(e.data().unwrap()["cancelled"], true);
    assert_eq!(h.calls.lock().unwrap().len(), 1)
}

#[tokio::test]
async fn missing_client_domain_signer() {
    let e = client()
        .sign_challenge(&domain_challenge(), &Sep10Credentials::new(&user()))
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP10_CLIENT_DOMAIN_SIGNER_MISSING))
}

#[tokio::test]
async fn ts_signatures_match() {
    let golden: Value = serde_json::from_str(include_str!("sep10.json")).unwrap();
    let proof = domain_challenge();
    assert_eq!(golden["challenge"], proof.to_xdr());
    let one = sign_sep10_transaction(proof.transaction(), TESTNET, &user())
        .await
        .unwrap();
    assert_eq!(wire::base64(&one).unwrap(), golden["client"]);
    let signed = client()
        .sign_challenge(
            &proof,
            &Sep10Credentials::new(&user()).with_domain_signer(&domain_signer()),
        )
        .await
        .unwrap();
    assert_eq!(signed.to_xdr(), golden["complete"])
}
#[tokio::test]
async fn automatic_exchange_waits_for_approval() -> Result<()> {
    let h = Http::new([offered10(), token10()]);
    let requests = h.clone();
    let signer = Wallet::new(&user(), move |tx, pass| {
        assert_eq!(requests.calls.lock().unwrap().len(), 1);
        wire::from_base64(user().sign_transaction_xdr(tx, pass)?)
    });
    let c = WebAuthClient::new(&config(), options45(&h, &Rpc::default()))?;
    let token = c
        .authenticate(
            &user().public_key().to_string(),
            Sep10Credentials::new(&signer),
            None,
        )
        .await?;
    assert_eq!(token.protocol(), Some(Protocol::Sep10));
    assert_eq!(h.calls.lock().unwrap().len(), 2);
    Ok(())
}

#[tokio::test]
async fn malformed_wallet_response() {
    let transport = Http::default();
    let wallet = Wallet::new(&user(), |_, _| {
        stellar_colibri::wire::from_base64("not valid XDR")
    });
    let challenge = pending10();
    let error = client10(&transport)
        .sign_challenge(&challenge, &Sep10Credentials::new(&wallet))
        .await
        .err()
        .unwrap();
    assert!(error.is(SEP10_SIGNING_FAILED));
    assert!(std::error::Error::source(&error).is_some());
    assert_eq!(challenge.to_xdr(), wire10());
    assert!(transport.calls.lock().unwrap().is_empty());
}
