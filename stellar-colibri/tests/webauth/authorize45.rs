use super::*;

struct Fails(ColibriError);
impl Targeted for Fails {
    fn signs_for(&self, _: &ScAddress) -> bool {
        true
    }
}
#[async_trait]
impl AuthEntrySigner for Fails {
    async fn sign_auth_entry(
        &self,
        _: &SorobanAuthorizationEntry,
        _: u32,
        _: &str,
        _: Option<&ScAddress>,
    ) -> Result<SorobanAuthorizationEntry> {
        Err(self.0.clone())
    }
}
fn context45() -> ContractAuthContext {
    ContractAuthContext {
        valid_until_ledger_seq: 106,
        network_passphrase: TESTNET.into(),
    }
}

#[tokio::test]
async fn state_transitions_preserve_verified_entries() -> Result<()> {
    let rpc = Rpc::new([latest(100), latest(101), success()]);
    let client = via(&rpc);
    let challenge = pending45();
    let mut copy = challenge.entries().clone().into_vec();
    creds(&mut copy[0]).nonce = 300;
    assert_eq!(auth::inspect(&challenge.entries()[0]).nonce, Some(42));
    let auth = client
        .authorize_challenge(&challenge, &empty_auth())
        .await?;
    assert_eq!(auth.original().to_xdr(), challenge.to_xdr());
    assert_eq!(auth.valid_until_ledger_seq(), 106);
    assert_eq!(
        auth::inspect(&challenge.entries()[0]).signature_expiration_ledger,
        Some(0)
    );
    assert_eq!(
        auth::inspect(&auth.entries()[0]).signature_expiration_ledger,
        Some(106)
    );
    assert_eq!(
        auth::inspect(&auth.entries()[1]).signature_expiration_ledger,
        Some(200)
    );
    let proof = client.prepare_challenge(&auth).await?;
    assert_eq!(proof.authorized().to_xdr(), auth.to_xdr());
    assert_eq!(proof.entries(), auth.entries());
    let mut receipt = proof.receipt().clone();
    receipt.read_only_footprint.push("changed".into());
    assert!(proof.receipt().read_only_footprint.is_empty());
    Ok(())
}

#[tokio::test]
async fn none_adapter_returns_exact_entry() -> Result<()> {
    let entry = pair().remove(0);
    let same = ContractAuth::none()
        .authorize(entry.clone(), context45())
        .await?;
    assert_eq!(same, entry);
    Ok(())
}

#[tokio::test]
async fn ed25519_adapter_binds_validity_and_passphrase() -> Result<()> {
    let entry = pair().remove(0);
    let signed = ContractAuth::ed25519(&user())
        .authorize(entry.clone(), context45())
        .await?;
    assert_eq!(signed, user().authorize_entry(&entry, 106, TESTNET, None)?);
    Ok(())
}

#[tokio::test]
async fn trait_adapter_can_sign_contract_account() -> Result<()> {
    let entry = pair().remove(0);
    let signed = ContractAuth::from_signer(&user())
        .authorize(entry, context45())
        .await?;
    let info = auth::inspect(&signed);
    assert_eq!(info.address, Some(&wallet_address()));
    assert_eq!(
        info.signers[0].signatures.as_ref().unwrap()[0].public_key,
        user().public_key()
    );
    Ok(())
}

#[tokio::test]
async fn custom_wallet_can_replace_entire_entry() -> Result<()> {
    let auth = ContractAuth::custom(|entry, ctx| async move {
        tokio::task::yield_now().await;
        assert_eq!(ctx.network_passphrase, TESTNET);
        assert_eq!(ctx.valid_until_ledger_seq, 106);
        assert_eq!(auth::inspect(&entry).signature_expiration_ledger, Some(106));
        Ok(entry45(user().address(), ScVal::I32(-3)))
    });
    let proof = via(&Rpc::new([latest(100)]))
        .authorize_challenge(&pending45(), &Sep45Credentials::new(auth))
        .await?;
    assert_eq!(
        proof.entries()[0],
        entry45(user().address(), ScVal::I32(-3))
    );
    assert_eq!(proof.entries()[1], pair()[1]);
    Ok(())
}

#[tokio::test]
async fn validates_challenge_origin_before_wallet_prompt() {
    let mut cfg = config();
    cfg.home_domain = "other.test".into();
    let client = Sep45Client::new(&cfg, options45(&Http::default(), &Rpc::default())).unwrap();
    let e = client
        .authorize_challenge(&pending45(), &empty_auth())
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP45_CLI_INVALID_STATE));
}

#[tokio::test]
async fn rejects_zero_validity_before_rpc() {
    let e = via(&Rpc::default())
        .authorize_challenge(&pending45(), &empty_auth().with_validity(0))
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP45_AUTH_INVALID_VALIDITY));
}

#[tokio::test]
async fn clamps_validity_without_overflow() -> Result<()> {
    let c = via(&Rpc::new([latest(199)]));
    let result = c
        .authorize_challenge(&pending45(), &empty_auth().with_validity(u32::MAX))
        .await?;
    assert_eq!(result.valid_until_ledger_seq(), 200);
    Ok(())
}

#[tokio::test]
async fn rejects_expired_server_proof() {
    let e = via(&Rpc::new([latest(200)]))
        .authorize_challenge(&pending45(), &empty_auth())
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP45_CHAL_SERVER_ENTRY_EXPIRED));
}

#[tokio::test]
async fn before_authorization_ledger_failure() {
    let r = Rpc::default();
    r.push(Err(http::TIMEOUT.failure()));
    let e = via(&r)
        .authorize_challenge(&pending45(), &empty_auth())
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP45_SIM_RPC_FAILED));
}

#[tokio::test]
async fn maps_handler_failure() {
    let auth = ContractAuth::custom(|_, _| async { Err(WEBAUTH_INVALID_ACCOUNT.failure()) });
    let e = via(&Rpc::new([latest(100)]))
        .authorize_challenge(&pending45(), &Sep45Credentials::new(auth))
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP45_AUTH_HANDLER_FAILED));
}

#[tokio::test]
async fn maps_invalid_returned_xdr() {
    let auth = ContractAuth::custom(|mut entry, _| async move {
        creds(&mut entry).signature = nested();
        Ok(entry)
    });
    let e = via(&Rpc::new([latest(100)]))
        .authorize_challenge(&pending45(), &Sep45Credentials::new(auth))
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP45_AUTH_INVALID_RETURNED_ENTRY));
}

#[tokio::test]
async fn domain_authorization_excludes_v2() {
    let mut entry = triple().remove(2);
    entry.credentials = SorobanCredentials::AddressV2(creds(&mut entry).clone());
    let e = sign_sep45_client_domain_entry(
        &entry,
        &domain_signer(),
        &domain_signer().public_key(),
        106,
        TESTNET,
    )
    .await
    .unwrap_err();
    assert!(e.is(SEP45_CHAL_UNSUPPORTED_CREDENTIAL_TYPE));
}

#[tokio::test]
async fn refuses_domain_entry_for_wrong_account() {
    let domain = domain_signer();
    let e = sign_sep45_client_domain_entry(&pair()[1], &domain, &domain.public_key(), 106, TESTNET)
        .await
        .unwrap_err();
    assert!(e.is(SEP45_CHAL_CLIENT_DOMAIN_SIGNING_KEY));
}

#[tokio::test]
async fn signs_discovered_client_domain() -> Result<()> {
    let proof = pending_domain45();
    let key = domain_signer();
    let result = via(&Rpc::new([latest(100)]))
        .authorize_challenge(&proof, &empty_auth().with_domain_signer(&key))
        .await?;
    assert_eq!(
        result.entries()[2],
        key.authorize_entry(&proof.entries()[2], 106, TESTNET, None)?
    );
    assert_eq!(result.entries()[1], proof.entries()[1]);
    Ok(())
}

#[tokio::test]
async fn requires_domain_signer() {
    let e = via(&Rpc::new([latest(100)]))
        .authorize_challenge(&pending_domain45(), &empty_auth())
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP45_AUTH_CLIENT_DOMAIN_SIGNER_MISSING));
}

#[tokio::test]
async fn rejects_wrong_domain_signer() {
    let e = via(&Rpc::new([latest(100)]))
        .authorize_challenge(
            &pending_domain45(),
            &empty_auth().with_domain_signer(&user()),
        )
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP45_CHAL_CLIENT_DOMAIN_SIGNING_KEY));
}

#[tokio::test]
async fn preserves_protocol_specific_domain_error() {
    let key = Fails(SEP45_CLI_INVALID_STATE.failure());
    let e = via(&Rpc::new([latest(100)]))
        .authorize_challenge(&pending_domain45(), &empty_auth().with_domain_signer(&key))
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP45_CLI_INVALID_STATE));
}

#[tokio::test]
async fn wraps_nonprotocol_domain_error() {
    let key = Fails(http::TIMEOUT.failure());
    let e = via(&Rpc::new([latest(100)]))
        .authorize_challenge(&pending_domain45(), &empty_auth().with_domain_signer(&key))
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP45_AUTH_HANDLER_FAILED));
}

#[tokio::test]
async fn authorization_and_simulation_vectors_match_byte_for_byte() -> Result<()> {
    let expected: Value = serde_json::from_str(include_str!("sep45.json")).unwrap();
    let challenge = pending_domain45();
    assert_eq!(challenge.to_xdr(), expected["challenge"]);
    let client = via(&Rpc::new([latest(100), latest(100), success()]));
    let signed = client
        .authorize_challenge(
            &challenge,
            &Sep45Credentials::new(ContractAuth::ed25519(&user()))
                .with_domain_signer(&domain_signer()),
        )
        .await?;
    assert_eq!(signed.to_xdr(), expected["authorized"]);
    let prepared = client.prepare_challenge(&signed).await?;
    assert_eq!(prepared.receipt().transaction_xdr, expected["simulation"]);
    Ok(())
}
