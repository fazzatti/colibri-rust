use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
// Public fixture from SEP-0053, v1.0.0.
const SEED: &str = "SAKICEVQLYWGSOJS4WW7HZJWAHZVEEBS527LHK5V4MLJALYKICQCJXMW";
fn published() -> LocalSigner {
    LocalSigner::from_secret(SEED).unwrap()
}
fn native() -> Arc<SigningKey> {
    Arc::new(SigningKey::from_bytes(&[1; 32]))
}

#[test]
fn shares_native_key_and_targets_self() {
    let key = native();
    let s = LocalSigner::from_keypair(key.clone()).hide_secret();
    assert_eq!(Arc::strong_count(&key), 2);
    assert_eq!(s.targets(), vec![local().address()]);
}

#[test]
fn caller_key_survives_disposal() {
    let key = native();
    let s = LocalSigner::from_keypair(key.clone());
    assert_eq!(s.secret_key().unwrap().0, key.to_bytes());
    s.destroy();
    assert_eq!(Arc::strong_count(&key), 1);
    assert!(LocalSigner::from_keypair(key).sign([1]).is_ok());
}

#[tokio::test]
async fn uses_native_key_for_envelope_and_message() {
    let s = LocalSigner::from_keypair(native());
    let signed = s.sign_transaction(&tx(), TESTNET).await.unwrap();
    assert_eq!(wire::base64(&signed).unwrap(), oracle("signed"));
    let message = MessageSigner::sign_message(&s, b"message").await.unwrap();
    s.destroy();
    assert!(verify_message(
        &MessageSigner::public_key(&s),
        b"message",
        &message
    ));
}

#[tokio::test]
async fn original_legacy_authorization_bytes() {
    let s = LocalSigner::from_keypair(native());
    let signed = s
        .sign_auth_entry(&entry(), 123, TESTNET, Some(&s.address()))
        .await
        .unwrap();
    assert_eq!(wire::base64(&signed).unwrap(), oracle("legacy"));
}

#[test]
fn independent_signing_adapter() {
    let key = native();
    let s = LocalSigner::from_keypair(key);
    let adapter: &dyn RawSigner = &s;
    let sig = adapter.sign_bytes(b"test").unwrap();
    assert!(verify_signature(&local().public_key(), b"test", &sig));
}

#[test]
fn rejects_public_only_key() {
    let err = LocalSigner::from_secret(&oracle("publicKey")).unwrap_err();
    assert!(err.is(SIG_LOC_007));
    assert!(err.meta.is_none());
}

#[test]
fn redacts_failed_seed_adaptation() {
    let err = LocalSigner::from_secret("secret_material").unwrap_err();
    assert!(err.is(SIG_LOC_008));
    assert!(!format!("{err:?}").contains("secret_material"));
}

#[test]
fn secret_constructor() {
    let s = LocalSigner::from_secret(SEED).unwrap();
    assert!(StrKeyType::PublicKey.validate(&s.public_key().to_string()));
}

#[test]
fn redacts_debug_output() {
    let s = published();
    assert!(!format!("{s:?}").contains(SEED));
    assert!(!format!("{:?}", s.secret_key().unwrap()).contains(SEED));
}

#[test]
fn exportable_by_default() {
    assert!(published().secret_key().is_ok());
}

#[test]
fn hidden_seed_still_signs() {
    let s = published().hide_secret();
    assert!(s.secret_key().is_err());
    assert!(s.sign([12]).is_ok());
}

#[test]
fn random_keys_are_independent() {
    let a = LocalSigner::generate_random();
    let b = LocalSigner::generate_random();
    assert_ne!(a.public_key(), b.public_key());
}

#[test]
fn random_key_is_exportable() {
    let s = LocalSigner::generate_random();
    let seed = s.secret_key().unwrap();
    assert_eq!(LocalSigner::from_seed(seed.0).public_key(), s.public_key());
}

#[test]
fn random_hidden_key() {
    assert!(
        LocalSigner::generate_random()
            .hide_secret()
            .secret_key()
            .unwrap_err()
            .is(SIG_LOC_002)
    );
}

#[test]
fn returns_original_seed() {
    assert_eq!(
        published()
            .secret_key()
            .unwrap()
            .as_unredacted()
            .to_string()
            .as_str(),
        SEED
    );
}

#[test]
fn hidden_state_is_shared() {
    let s = published();
    let _private = s.clone().hide_secret();
    assert!(s.secret_key().unwrap_err().is(SIG_LOC_002));
}

#[test]
fn no_seed_after_destroy() {
    let s = local();
    s.destroy();
    assert!(s.secret_key().unwrap_err().is(SIG_LOC_003));
}

#[test]
fn public_key_is_canonical() {
    assert_eq!(local().public_key().to_string(), oracle("publicKey"));
}

#[test]
fn public_key_is_stable() {
    let s = local();
    assert_eq!(s.public_key(), s.public_key());
    s.destroy();
    assert_eq!(s.public_key(), local().public_key());
}

#[test]
fn ed25519_key_matches_account() {
    assert_eq!(
        EnvelopeSigner::signer_key(&local()).to_string(),
        oracle("publicKey")
    );
}

#[test]
fn targets_own_key() {
    let s = local();
    assert!(Targeted::signs_for(&s, &s.address()));
}

#[test]
fn unknown_account_is_not_targeted() {
    assert!(!local().signs_for(&ScAddress::Account(account_id([2; 32]))));
}

#[test]
fn targets_another_account() {
    let s = local();
    let address = ScAddress::Account(account_id([3; 32]));
    s.add_target(address.clone());
    assert!(s.signs_for(&address));
}

#[test]
fn targets_a_contract() {
    let s = local();
    s.add_target(contract());
    assert!(s.signs_for(&contract()));
}

#[test]
fn removed_target_no_longer_matches() {
    let s = local();
    s.add_target(contract());
    s.remove_target(&contract()).unwrap();
    assert!(!s.signs_for(&contract()));
}

#[test]
fn adds_public_key() {
    let s = local();
    let other = published().address();
    s.add_target(other.clone());
    assert_eq!(s.targets()[1], other);
}

#[test]
fn adds_contract() {
    let s = local();
    s.add_target(contract());
    assert_eq!(s.targets()[1], contract());
}

#[test]
fn suppresses_duplicate_targets() {
    let s = local();
    s.add_target(contract());
    s.add_target(contract());
    assert_eq!(s.targets().len(), 2);
}

#[test]
fn single_initial_target() {
    let s = local();
    assert_eq!(s.targets(), vec![s.address()]);
}

#[test]
fn stable_target_order() {
    let s = local();
    s.add_target(contract());
    s.add_target(published().address());
    assert_eq!(
        s.targets(),
        vec![s.address(), contract(), published().address()]
    );
}

#[test]
fn removes_an_added_target() {
    let s = local();
    s.add_target(published().address());
    s.remove_target(&published().address()).unwrap();
    assert_eq!(s.targets(), vec![s.address()]);
}

#[test]
fn cannot_remove_master() {
    let s = local();
    assert!(s.remove_target(&s.address()).unwrap_err().is(SIG_LOC_001));
    assert!(s.signs_for(&s.address()));
}

#[test]
fn no_op_on_absent_target() {
    let s = local();
    s.remove_target(&contract()).unwrap();
    assert_eq!(s.targets(), vec![s.address()]);
}

#[test]
fn signed_xdr_matches_expected_encoding() {
    let original = tx();
    assert_eq!(
        local().sign_transaction_xdr(&original, TESTNET).unwrap(),
        oracle("signed")
    );
    assert!(signatures(&original).is_empty());
}

#[test]
fn no_transaction_signing_after_destroy() {
    let s = local();
    s.destroy();
    assert!(
        s.sign_transaction_xdr(&tx(), TESTNET)
            .unwrap_err()
            .is(SIG_LOC_003)
    );
}

#[test]
fn raw_signature_is_64_bytes() {
    assert_eq!(local().sign(b"hi").unwrap().len(), 64);
}

#[test]
fn verifies_signature_with_public_key() {
    let signature = local().sign(b"hi").unwrap();
    assert!(verify_signature(&local().public_key(), b"hi", &signature));
}

#[test]
fn accepts_byte_views() {
    let data = vec![1, 2, 3];
    let signature = local().sign(&data).unwrap();
    assert!(local().verify_signature(data.as_slice(), signature));
}

#[test]
fn different_bytes_change_the_signature() {
    assert_ne!(local().sign([0]).unwrap(), local().sign([1]).unwrap());
}

#[test]
fn no_raw_signing_after_destroy() {
    let s = local();
    s.destroy();
    assert!(s.sign([1]).unwrap_err().is(SIG_LOC_003));
}

#[test]
fn validates_own_signature() {
    let s = published();
    assert!(s.verify_signature([42], s.sign([42]).unwrap()));
}

#[test]
fn invalid_signature() {
    assert!(!local().verify_signature([1], [42; 64]));
    assert!(!local().verify_signature([1], [0; 3]));
}

#[test]
fn non_point_public_key() {
    assert!(ed25519_dalek::VerifyingKey::from_bytes(&[2; 32]).is_err());
    assert!(!verify_signature(&account_id([2; 32]), b"", &[0; 64]));
}

#[test]
fn different_data_rejected() {
    assert!(!local().verify_signature([1], local().sign([0]).unwrap()));
}

#[test]
fn different_key_rejected() {
    assert!(!local().verify_signature([3], published().sign([3]).unwrap()));
}

#[test]
fn verification_survives_destruction() {
    let s = local();
    let sig = s.sign([0]).unwrap();
    s.destroy();
    assert!(s.verify_signature([0], sig));
}

#[test]
fn signed_v2_matches_expected_encoding() {
    assert_eq!(
        wire::base64(&local().authorize_entry(&v2(), 123, TESTNET, None).unwrap()).unwrap(),
        oracle("v2")
    );
}

#[test]
fn no_authorization_after_destroy() {
    let s = local();
    s.destroy();
    assert!(
        s.authorize_entry(&v2(), 123, TESTNET, None)
            .unwrap_err()
            .is(SIG_LOC_003)
    );
}

#[test]
fn destroying_one_handle_invalidates_others() {
    let s = local();
    let other = s.clone();
    assert!(!other.is_destroyed());
    s.destroy();
    assert!(other.is_destroyed());
}

#[test]
fn idempotent_destroy() {
    let s = local();
    s.destroy();
    s.destroy();
    assert!(s.is_destroyed());
}

#[test]
fn drops_key_reference_on_scope_exit() {
    let key = native();
    let weak = Arc::downgrade(&key);
    {
        let _signer = LocalSigner::from_keypair(key);
    }
    assert!(weak.upgrade().is_none());
}

#[test]
fn public_json() {
    assert_eq!(
        serde_json::to_value(local()).unwrap(),
        serde_json::json!({"publicKey":oracle("publicKey")})
    );
}

#[test]
fn no_secret_in_json() {
    assert!(!serde_json::to_string(&published()).unwrap().contains(SEED));
}

#[test]
fn sep53_english_vector() {
    let sig=STANDARD.decode("fO5dbYhXUhBMhe6kId/cuVq/AfEnHRHEvsP8vXh03M1uLpi5e46yO2Q8rEBzu3feXQewcQE5GArp88u6ePK6BA==").unwrap();
    let s = published();
    assert_eq!(s.sign_message("Hello, World!").unwrap().as_slice(), sig);
    s.destroy();
    assert!(s.verify_message("Hello, World!", sig));
}

#[test]
fn sep53_japanese_vector() {
    let sig=STANDARD.decode("CDU265Xs8y3OWbB/56H9jPgUss5G9A0qFuTqH2zs2YDgTm+++dIfmAEceFqB7bhfN3am59lCtDXrCtwH2k1GBA==").unwrap();
    let s = published();
    assert_eq!(
        s.sign_message("こんにちは、世界！").unwrap().as_slice(),
        sig
    );
    assert!(s.verify_message("こんにちは、世界！", &sig));
    assert!(!s.verify_message("wrong message", &sig));
}

#[test]
fn sep53_binary_vector() {
    let data = STANDARD
        .decode("2zZDP1sa1BVBfLP7TeeMk3sUbaxAkUhBhDiNdrksaFo=")
        .unwrap();
    let sig=STANDARD.decode("VA1+7hefNwv2NKScH6n+Sljj15kLAge+M2wE7fzFOf+L0MMbssA1mwfJZRyyrhBORQRle10X1Dxpx+UOI4EbDQ==").unwrap();
    assert_eq!(published().sign_message(&data).unwrap().as_slice(), sig);
    assert!(published().verify_message(data, sig));
}

#[test]
fn sep53_domain_and_utf8() {
    let message = "Approve revision 42: olá 🐦";
    let s = published();
    let sig = s.sign_message(message).unwrap();
    assert_eq!(sig, s.sign_message(message.as_bytes()).unwrap());
    assert!(!s.verify_signature(message, sig));
    assert!(!s.verify_message(message, s.sign(message).unwrap()));
}

#[test]
fn empty_and_non_utf8() {
    let s = local();
    assert!(s.verify_message("", s.sign_message("").unwrap()));
    assert!(s.verify_message([0, 255, 128], s.sign_message([0, 255, 128]).unwrap()));
}

#[test]
fn destroyed_message_signer() {
    let s = local();
    s.destroy();
    assert!(s.sign_message("message").unwrap_err().is(SIG_LOC_004));
}
struct OnlyMessage;
#[async_trait]
impl MessageSigner for OnlyMessage {
    fn public_key(&self) -> AccountId {
        local().public_key()
    }
    async fn sign_message(&self, data: &[u8]) -> Result<[u8; 64]> {
        local().sign_message(data)
    }
}

#[tokio::test]
async fn message_only_provider() {
    let provider: &dyn MessageSigner = &OnlyMessage;
    let signature = provider.sign_message(b"test").await.unwrap();
    assert!(verify_message(&provider.public_key(), b"test", &signature));
    assert!(Signers::default().envelopes.is_empty());
}

#[test]
fn keypair_capabilities_share_a_signer() {
    let signers = Signers::from(local());
    assert_eq!(signers.envelopes.len(), 1);
    assert_eq!(signers.auth.len(), 1);
    assert!(signers.preauthorized.is_empty());
}

#[test]
fn build_separate_capabilities() {
    let s = Signers::default()
        .with_envelope(local())
        .with_auth(tree())
        .with_preauthorization(PreAuthorizedTransactionSigner::from_hash([0; 32]).unwrap());
    assert_eq!(s.envelopes.len(), 1);
    assert_eq!(s.auth.len(), 1);
    assert_eq!(s.preauthorized.len(), 1);
}
