use super::*;
use stellar_colibri::{
    TransactionBuilder, TransactionPreconditions,
    auth::OperationThreshold,
    processes::{EnvelopeRequirement, sign_envelope},
    transaction, wrap_fee_bump,
};
fn requirement(id: AccountId) -> EnvelopeRequirement {
    EnvelopeRequirement {
        address: id,
        threshold: OperationThreshold::Medium,
    }
}
fn required() -> [EnvelopeRequirement; 1] {
    [requirement(local().public_key())]
}
fn other() -> LocalSigner {
    LocalSigner::from_seed([2; 32])
}
fn extra(key: SignerKey) -> TransactionEnvelope {
    TransactionBuilder::new(local().public_key())
        .sequence(1)
        .operation(Operation::default())
        .preconditions(TransactionPreconditions {
            extra_signers: vec![key],
            ..Default::default()
        })
        .build()
        .unwrap()
}
enum External {
    Identity,
    Target,
    Missing,
    Mutated,
    WrongNetwork,
    Unverified,
}
impl Targeted for External {
    fn signs_for(&self, _: &ScAddress) -> bool {
        true
    }
    fn try_signs_for(&self, _: &ScAddress) -> Result<bool> {
        if matches!(self, Self::Target) {
            Err(GEN_000.failure())
        } else {
            Ok(true)
        }
    }
}
#[async_trait]
impl EnvelopeSigner for External {
    fn signer_key(&self) -> SignerKey {
        local().signer_key()
    }
    fn try_signer_key(&self) -> Result<SignerKey> {
        if matches!(self, Self::Identity) {
            Err(GEN_000.failure())
        } else {
            Ok(local().signer_key())
        }
    }
    async fn sign_transaction(
        &self,
        e: &TransactionEnvelope,
        pass: &str,
    ) -> Result<TransactionEnvelope> {
        match self {
            Self::Missing => Ok(e.clone()),
            Self::Mutated => local().sign_envelope(&transaction::with_fee(e, 201), pass),
            Self::WrongNetwork => local().sign_envelope(e, "other"),
            Self::Unverified => append_signature(e, DecoratedSignature::default()),
            _ => panic!("unexpected request"),
        }
    }
}
struct Unavailable;
impl Targeted for Unavailable {
    fn signs_for(&self, _: &ScAddress) -> bool {
        true
    }
}
#[async_trait]
impl PreAuthTransactionSigner for Unavailable {
    fn signer_key(&self) -> SignerKey {
        SignerKey::PreAuthTx(Default::default())
    }
    async fn authorizes_transaction(&self, _: &TransactionEnvelope, _: &str) -> Result<bool> {
        Err(GEN_000.failure())
    }
}

#[tokio::test]
async fn ignores_auth_only_providers() {
    let signers = Signers::default().with_auth(tree());
    let e = sign_envelope(&tx(), &required(), &signers, TESTNET)
        .await
        .unwrap_err();
    assert!(e.is(SEN_003));
    assert_eq!(
        e.meta.as_ref().unwrap()["data"]["requiredSigner"],
        oracle("publicKey")
    );
}

#[tokio::test]
async fn signs_for_single_requirement() {
    let signed = sign_envelope(&tx(), &required(), &local().into(), TESTNET)
        .await
        .unwrap();
    assert_eq!(wire::base64(&signed).unwrap(), oracle("signed"));
}

#[tokio::test]
async fn ignores_unrelated_provider() {
    let unrelated = other();
    unrelated.destroy();
    let signers = Signers::from(local()).with_envelope(unrelated);
    let signed = sign_envelope(&tx(), &required(), &signers, TESTNET)
        .await
        .unwrap();
    assert_eq!(signatures(&signed).len(), 1);
}

#[tokio::test]
async fn independent_accounts_in_requirement_order() {
    let signers = Signers::from(local()).with_keypair(other());
    let required = [
        requirement(other().public_key()),
        requirement(local().public_key()),
    ];
    let signed = sign_envelope(&tx(), &required, &signers, TESTNET)
        .await
        .unwrap();
    assert_eq!(signatures(&signed).len(), 2);
    assert_eq!(signatures(&signed)[0].hint, hint(&other().public_key()));
    assert_eq!(signatures(&signed)[1].hint, hint(&local().public_key()));
}

#[tokio::test]
async fn deduplicates_repeated_requirements() {
    let req = [required()[0].clone(), required()[0].clone()];
    let e = sign_envelope(&tx(), &req, &local().into(), TESTNET)
        .await
        .unwrap();
    assert_eq!(signatures(&e).len(), 1);
}

#[tokio::test]
async fn signs_outer_transaction() {
    let inner = other().sign_envelope(&tx(), TESTNET).unwrap();
    let bump = wrap_fee_bump(&inner, local().public_key(), 115).unwrap();
    let signed = sign_envelope(&bump, &required(), &local().into(), TESTNET)
        .await
        .unwrap();
    assert_eq!(signatures(&signed).len(), 1);
    let TransactionEnvelope::TxFeeBump(e) = signed else {
        panic!()
    };
    assert_eq!(
        TransactionEnvelope::Tx(transaction::inner(&e).clone()),
        inner
    );
}

#[tokio::test]
async fn empty_requirements() {
    assert!(
        sign_envelope(&tx(), &[], &local().into(), TESTNET)
            .await
            .unwrap_err()
            .is(SEN_001)
    );
}

#[tokio::test]
async fn no_signers() {
    assert!(
        sign_envelope(&tx(), &required(), &Signers::default(), TESTNET)
            .await
            .unwrap_err()
            .is(SEN_002)
    );
}

#[tokio::test]
async fn no_matching_account() {
    assert!(
        sign_envelope(&tx(), &required(), &other().into(), TESTNET)
            .await
            .unwrap_err()
            .is(SEN_003)
    );
}

#[tokio::test]
async fn invalid_provider_response() {
    let signers = Signers::default().with_envelope(External::Missing);
    assert!(
        sign_envelope(&tx(), &required(), &signers, TESTNET)
            .await
            .unwrap_err()
            .is(SEN_014)
    );
}

#[tokio::test]
async fn provider_signing_failure() {
    let key = local();
    key.destroy();
    assert!(
        sign_envelope(&tx(), &required(), &key.into(), TESTNET)
            .await
            .unwrap_err()
            .is(SEN_004)
    );
}

#[tokio::test]
async fn account_targeted_hash_x() {
    let hash = HashXSigner::from_preimage(b"colibri").unwrap();
    hash.add_target(local().public_key());
    let signers = Signers::default().with_envelope(hash);
    let e = sign_envelope(&tx(), &required(), &signers, TESTNET)
        .await
        .unwrap();
    assert_eq!(wire::base64(&e).unwrap(), oracle("hashXSigned"));
}

#[tokio::test]
async fn exact_hash_x_needs_no_target() {
    let key = HashXSigner::from_preimage(b"data").unwrap();
    let e = extra(key.signer_key());
    let signed = sign_envelope(
        &e,
        &required(),
        &Signers::from(local()).with_envelope(key),
        TESTNET,
    )
    .await
    .unwrap();
    assert_eq!(signatures(&signed)[1].signature.0.as_slice(), b"data");
}

#[tokio::test]
async fn exact_signed_payload() {
    let key = Ed25519SignedPayloadSigner::from_payload(other(), b"abc").unwrap();
    let e = extra(key.signer_key());
    let signed = sign_envelope(
        &e,
        &required(),
        &Signers::from(local()).with_envelope(key),
        TESTNET,
    )
    .await
    .unwrap();
    assert!(other().verify_signature(b"abc", signatures(&signed)[1].signature.0.as_slice()));
}

#[tokio::test]
async fn extra_and_account_same_signer() {
    let signed = sign_envelope(
        &extra(local().signer_key()),
        &required(),
        &local().into(),
        TESTNET,
    )
    .await
    .unwrap();
    assert_eq!(signatures(&signed).len(), 1);
}

#[tokio::test]
async fn exact_preauthorization_adds_nothing() {
    let key = PreAuthorizedTransactionSigner::from_transaction(&tx(), TESTNET).unwrap();
    key.add_target(local().public_key());
    let signers = Signers::default().with_preauthorization(key);
    let signed = sign_envelope(&tx(), &required(), &signers, TESTNET)
        .await
        .unwrap();
    assert_eq!(signed, tx());
}

#[tokio::test]
async fn preauth_covers_same_tx_with_signature() {
    let key = PreAuthorizedTransactionSigner::from_transaction(&tx(), TESTNET).unwrap();
    key.add_target(other().public_key());
    let signers = Signers::from(local()).with_preauthorization(key);
    let e = sign_envelope(
        &tx(),
        &[
            requirement(local().public_key()),
            requirement(other().public_key()),
        ],
        &signers,
        TESTNET,
    )
    .await
    .unwrap();
    assert_eq!(signatures(&e).len(), 1);
}

#[tokio::test]
async fn preauth_fee_bump() {
    let bump = wrap_fee_bump(&tx(), local().public_key(), 110).unwrap();
    let key = PreAuthorizedTransactionSigner::from_transaction(&bump, TESTNET).unwrap();
    key.add_target(local().public_key());
    let signers = Signers::default().with_preauthorization(key);
    assert_eq!(
        sign_envelope(&bump, &required(), &signers, TESTNET)
            .await
            .unwrap(),
        bump
    );
}

#[tokio::test]
async fn identity_failure() {
    let signers = Signers::default().with_envelope(External::Identity);
    assert!(
        sign_envelope(&tx(), &required(), &signers, TESTNET)
            .await
            .unwrap_err()
            .is(SEN_005)
    );
}

#[tokio::test]
async fn target_failure() {
    let signers = Signers::default().with_envelope(External::Target);
    assert!(
        sign_envelope(&tx(), &required(), &signers, TESTNET)
            .await
            .unwrap_err()
            .is(SEN_010)
    );
}

#[tokio::test]
async fn duplicate_matching_identities() {
    let signers = Signers::from(local()).with_keypair(local());
    assert!(
        sign_envelope(&tx(), &required(), &signers, TESTNET)
            .await
            .unwrap_err()
            .is(SEN_006)
    );
}

#[tokio::test]
async fn ambiguous_signers() {
    let another = other();
    another.add_target(local().address());
    let signers = Signers::from(local()).with_keypair(another);
    assert!(
        sign_envelope(&tx(), &required(), &signers, TESTNET)
            .await
            .unwrap_err()
            .is(SEN_009)
    );
}

#[tokio::test]
async fn missing_extra() {
    assert!(
        sign_envelope(
            &extra(other().signer_key()),
            &required(),
            &local().into(),
            TESTNET
        )
        .await
        .unwrap_err()
        .is(SEN_007)
    );
}

#[tokio::test]
async fn duplicate_extra() {
    let signers = Signers::from(local())
        .with_keypair(other())
        .with_keypair(other());
    assert!(
        sign_envelope(&extra(other().signer_key()), &required(), &signers, TESTNET)
            .await
            .unwrap_err()
            .is(SEN_006)
    );
}

#[tokio::test]
async fn disallows_preauth_extra() {
    let e = extra(SignerKey::PreAuthTx(Uint256([1; 32])));
    assert!(
        sign_envelope(&e, &required(), &local().into(), TESTNET)
            .await
            .unwrap_err()
            .is(SEN_008)
    );
}

#[tokio::test]
async fn preauthorization_mismatch() {
    let key = PreAuthorizedTransactionSigner::from_transaction(&tx(), "wrong").unwrap();
    key.add_target(local().public_key());
    assert!(
        sign_envelope(
            &tx(),
            &required(),
            &Signers::default().with_preauthorization(key),
            TESTNET
        )
        .await
        .unwrap_err()
        .is(SEN_012)
    );
}

#[tokio::test]
async fn preauthorization_check_failure() {
    let signers = Signers::default().with_preauthorization(Unavailable);
    assert!(
        sign_envelope(&tx(), &required(), &signers, TESTNET)
            .await
            .unwrap_err()
            .is(SEN_011)
    );
}

#[tokio::test]
async fn rejects_payload_mutation() {
    let signers = Signers::default().with_envelope(External::Mutated);
    assert!(
        sign_envelope(&tx(), &required(), &signers, TESTNET)
            .await
            .unwrap_err()
            .is(SEN_014)
    );
}

#[tokio::test]
async fn rejects_wrong_network() {
    let signers = Signers::default().with_envelope(External::WrongNetwork);
    assert!(
        sign_envelope(&tx(), &required(), &signers, TESTNET)
            .await
            .unwrap_err()
            .is(SEN_014)
    );
}

#[tokio::test]
async fn invalid_output_hint() {
    let signers = Signers::default().with_envelope(External::Unverified);
    assert!(
        sign_envelope(&tx(), &required(), &signers, TESTNET)
            .await
            .unwrap_err()
            .is(SEN_014)
    );
}

#[tokio::test]
async fn bounded_payload_from_custom_signer() {
    let mut e = entry();
    for _ in 0..50 {
        e.root_invocation = SorobanAuthorizedInvocation {
            sub_invocations: vec![e.root_invocation].try_into().unwrap(),
            ..Default::default()
        };
    }
    let builder = TransactionBuilder::new(local().public_key())
        .operation(hosted(vec![entry()]))
        .sequence(0);
    let mut deep = builder.build().unwrap();
    *deep.auths_mut().next().unwrap() = e;
    let signers = Signers::default().with_envelope(External::Unverified);
    assert!(
        sign_envelope(&deep, &required(), &signers, TESTNET)
            .await
            .unwrap_err()
            .is(SEN_014)
    );
}

#[tokio::test]
async fn provider_cannot_hide_signature_overflow() {
    let e = TransactionEnvelope::Tx(TransactionV1Envelope {
        signatures: vec![DecoratedSignature::default(); 20].try_into().unwrap(),
        ..Default::default()
    });
    let signers = Signers::default().with_envelope(External::Missing);
    assert!(
        sign_envelope(&e, &required(), &signers, TESTNET)
            .await
            .unwrap_err()
            .is(SEN_014)
    );
}

#[test]
fn malformed_hash_x_hint() {
    let key = SignerKey::HashX(Uint256([1; 32]));
    assert!(!verify_decorated(&key, &[0; 32], &Default::default()));
}

#[test]
fn no_decorated_preauth() {
    assert!(!verify_decorated(
        &SignerKey::PreAuthTx(Uint256([0; 32])),
        &[0; 32],
        &Default::default()
    ));
}

#[test]
fn envelope_only_can_sign() {
    let signers = Signers::default().with_envelope(local());
    assert_eq!(signers.envelopes.len(), 1);
    assert!(signers.auth.is_empty());
}

#[test]
fn preauth_capability() {
    let signers = Signers::default()
        .with_preauthorization(PreAuthorizedTransactionSigner::from_hash([0; 32]).unwrap());
    assert_eq!(signers.preauthorized.len(), 1);
    assert!(signers.envelopes.is_empty());
}

#[test]
fn includes_both_keypair_roles() {
    let signers = Signers::from(local());
    assert_eq!(signers.envelopes.len(), 1);
    assert_eq!(signers.auth.len(), 1);
}

#[test]
fn empty_roles_cannot_sign() {
    let signers = Signers::default();
    assert!(signers.envelopes.is_empty());
    assert!(signers.preauthorized.is_empty());
    assert!(signers.auth.is_empty());
}
