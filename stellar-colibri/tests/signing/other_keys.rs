use super::*;
use rand::{CryptoRng, RngCore};
use std::io;
use stellar_colibri::hash;
struct Rejected;
impl SignableTransaction for Rejected {
    fn digest(&self, _: &str) -> Result<[u8; 32]> {
        Err(GEN_000.failure())
    }
    fn signed_with(&self, _: DecoratedSignature) -> Result<Self> {
        Err(GEN_000.failure())
    }
    fn envelope_xdr(&self) -> Result<String> {
        panic!("cannot append")
    }
}
struct NoEncoding;
impl SignableTransaction for NoEncoding {
    fn digest(&self, _: &str) -> Result<[u8; 32]> {
        Ok([0; 32])
    }
    fn signed_with(&self, _: DecoratedSignature) -> Result<Self> {
        Ok(Self)
    }
    fn envelope_xdr(&self) -> Result<String> {
        Err(GEN_000.failure())
    }
}
struct BrokenRandom;
impl CryptoRng for BrokenRandom {}
impl RngCore for BrokenRandom {
    fn next_u32(&mut self) -> u32 {
        panic!()
    }
    fn next_u64(&mut self) -> u64 {
        panic!()
    }
    fn fill_bytes(&mut self, _: &mut [u8]) {
        panic!()
    }
    fn try_fill_bytes(&mut self, _: &mut [u8]) -> std::result::Result<(), rand::Error> {
        Err(rand::Error::new(io::Error::other("disabled")))
    }
}
struct MissingKey;
impl RawSigner for MissingKey {
    fn signing_account(&self) -> Result<AccountId> {
        Err(GEN_000.failure())
    }
    fn sign_bytes(&self, _: &[u8]) -> Result<[u8; 64]> {
        panic!()
    }
}
fn hash_x() -> HashXSigner {
    HashXSigner::from_preimage(b"colibri").unwrap()
}
fn payload() -> Ed25519SignedPayloadSigner {
    Ed25519SignedPayloadSigner::from_payload(local(), [9]).unwrap()
}
fn preauth() -> PreAuthorizedTransactionSigner {
    PreAuthorizedTransactionSigner::from_transaction(&tx(), TESTNET).unwrap()
}
fn deep() -> TransactionEnvelope {
    let mut e = entry();
    for _ in 0..45 {
        e.root_invocation = SorobanAuthorizedInvocation {
            sub_invocations: vec![e.root_invocation].try_into().unwrap(),
            ..Default::default()
        };
    }
    let mut envelope = TransactionV1Envelope::default();
    envelope.tx.operations = vec![hosted(vec![e])].try_into().unwrap();
    TransactionEnvelope::Tx(envelope)
}

#[test]
fn hash_x_key_matches_expected_encoding() {
    assert_eq!(hash_x().hash(), hash(b"colibri"));
    assert_eq!(hash_x().signer_key().to_string(), oracle("hashX"));
}

#[test]
fn hash_x_targets_and_bytes_are_defensive() {
    let s = hash_x();
    s.preimage().unwrap().fill(0);
    s.add_target(local().public_key());
    s.targets().clear();
    assert_eq!(s.preimage().unwrap().as_slice(), b"colibri");
    assert!(s.signs_for(&local().address()));
    s.remove_target(&local().public_key());
    assert!(!s.signs_for(&local().address()));
}

#[tokio::test]
async fn decorated_preimage_matches_expected_encoding() {
    let signed = hash_x().sign_transaction(&tx(), TESTNET).await.unwrap();
    assert_eq!(signatures(&signed)[0].signature.0.as_slice(), b"colibri");
    assert_eq!(wire::base64(&signed).unwrap(), oracle("hashXSigned"));
    assert_eq!(
        hash_x().sign_transaction_xdr(&tx()).unwrap(),
        oracle("hashXSigned")
    );
}

#[test]
fn random_preimage_is_32_bytes_and_can_be_hidden() {
    let s = HashXSigner::generate_random().unwrap();
    assert_eq!(s.preimage().unwrap().len(), 32);
    let hidden = s.hide_preimage();
    assert!(hidden.preimage().unwrap_err().is(SIG_HSX_002));
    assert!(hidden.sign(&tx()).is_ok());
}

#[test]
fn preimage_size_limit() {
    assert!(HashXSigner::from_preimage([1; 64]).is_ok());
    assert!(
        HashXSigner::from_preimage([1; 65])
            .err()
            .unwrap()
            .is(SIG_HSX_001)
    );
}

#[test]
fn reports_random_source_error() {
    assert!(
        HashXSigner::with_rng(&mut BrokenRandom)
            .err()
            .unwrap()
            .is(SIG_HSX_004)
    );
}

#[test]
fn preimage_append_failure() {
    assert!(
        hash_x()
            .sign_transaction_xdr(&Rejected)
            .unwrap_err()
            .is(SIG_HSX_007)
    );
}

#[test]
fn preimage_serialization_failure() {
    assert!(
        hash_x()
            .sign_transaction_xdr(&NoEncoding)
            .unwrap_err()
            .is(SIG_HSX_008)
    );
}

#[test]
fn idempotent_preimage_destruction() {
    let s = hash_x();
    s.destroy();
    s.destroy();
    assert!(s.preimage().unwrap_err().is(SIG_HSX_003));
    assert!(s.sign(&tx()).unwrap_err().is(SIG_HSX_003));
}

#[test]
fn shared_preimage_lifetime() {
    let s = hash_x();
    let copy = s.clone();
    s.destroy();
    drop(s);
    assert!(copy.preimage().unwrap_err().is(SIG_HSX_003));
}

#[tokio::test]
async fn preauth_key_matches_expected_encoding_and_one_network() {
    let s = preauth();
    assert_eq!(s.signer_key().to_string(), oracle("preauth"));
    assert!(s.authorizes_transaction(&tx(), TESTNET).await.unwrap());
    assert!(!s.authorizes(&tx(), "other network").unwrap());
}

#[test]
fn raw_hash_and_encoded_key_are_equivalent() {
    let from_key = PreAuthorizedTransactionSigner::from_key(&oracle("preauth")).unwrap();
    let from_hash =
        PreAuthorizedTransactionSigner::from_hash(tx().digest(TESTNET).unwrap()).unwrap();
    assert_eq!(from_key.hash(), from_hash.hash());
    assert_eq!(from_key.signer_key(), from_hash.signer_key());
}

#[test]
fn preauth_targets_and_hash_are_defensive() {
    let s = preauth();
    s.hash().fill(0);
    assert_ne!(s.hash(), [0; 32]);
    s.add_target(local().public_key());
    s.targets().clear();
    assert!(s.signs_for(&local().address()));
    s.remove_target(&local().public_key());
    assert!(!s.signs_for(&local().address()));
}

#[test]
fn rejects_invalid_hash_length() {
    assert!(
        PreAuthorizedTransactionSigner::from_hash([0; 33])
            .err()
            .unwrap()
            .is(SIG_PAT_001)
    );
    assert!(
        PreAuthorizedTransactionSigner::from_hash([])
            .err()
            .unwrap()
            .is(SIG_PAT_001)
    );
}

#[test]
fn rejects_invalid_preauth_strkey() {
    assert!(
        PreAuthorizedTransactionSigner::from_key(&oracle("publicKey"))
            .err()
            .unwrap()
            .is(SIG_PAT_003)
    );
}

#[test]
fn preauth_creation_hash_failure() {
    assert!(
        PreAuthorizedTransactionSigner::from_transaction(&Rejected, TESTNET)
            .err()
            .unwrap()
            .is(SIG_PAT_002)
    );
}

#[test]
fn preauth_matching_hash_failure() {
    assert!(
        preauth()
            .authorizes(&Rejected, TESTNET)
            .unwrap_err()
            .is(SIG_PAT_005)
    );
}

#[test]
fn payload_key_matches_expected_encoding() {
    let s = payload();
    assert_eq!(s.signer_key().to_string(), oracle("payload"));
    assert_eq!(s.public_key(), &local().public_key());
    assert_eq!(s.payload(), &[9]);
}

#[test]
fn payload_bound_to_one_digest() {
    let s = Ed25519SignedPayloadSigner::for_transaction(local(), &tx(), TESTNET).unwrap();
    assert_eq!(s.payload(), tx().hash(hash(TESTNET)).unwrap());
}

#[tokio::test]
async fn short_payload_signature_and_hint_match_expected_encodings() {
    let signed = payload().sign_transaction(&tx(), TESTNET).await.unwrap();
    let decorated = &signatures(&signed)[0];
    let mut expected = hint(&local().public_key());
    expected.0[0] ^= 9;
    assert_eq!(decorated.hint, expected);
    assert!(local().verify_signature([9], decorated.signature.0.as_slice()));
    assert_eq!(wire::base64(&signed).unwrap(), oracle("payloadSigned"));
    assert_eq!(
        payload().sign_transaction_xdr(&tx()).unwrap(),
        oracle("payloadSigned")
    );
}

#[test]
fn long_payload_uses_final_four_bytes() {
    let s = Ed25519SignedPayloadSigner::from_payload(local(), [1, 2, 3, 4, 5]).unwrap();
    let signature = s.sign(&tx()).unwrap();
    let [a, b, c, d] = hint(&local().public_key()).0;
    assert_eq!(
        signatures(&signature)[0].hint.0,
        [a ^ 2, b ^ 3, c ^ 4, d ^ 5]
    );
}

#[test]
fn payload_and_targets_are_defensive() {
    let s = payload();
    s.payload().to_vec().fill(0);
    assert_eq!(s.payload(), [9]);
    s.add_target(local().public_key());
    s.targets().clear();
    assert!(s.signs_for(&local().address()));
    s.remove_target(&local().public_key());
    assert!(!s.signs_for(&local().address()));
}

#[test]
fn invalid_lengths() {
    assert!(
        Ed25519SignedPayloadSigner::from_payload(local(), [])
            .err()
            .unwrap()
            .is(SIG_SPL_001)
    );
    assert!(
        Ed25519SignedPayloadSigner::from_payload(local(), [0; 65])
            .err()
            .unwrap()
            .is(SIG_SPL_001)
    );
    assert!(Ed25519SignedPayloadSigner::from_payload(local(), [0; 64]).is_ok());
}

#[test]
fn provider_key_lookup_failed() {
    assert!(
        Ed25519SignedPayloadSigner::from_payload(MissingKey, [9])
            .err()
            .unwrap()
            .is(SIG_SPL_002)
    );
}

#[test]
fn future_payload_hash_failure() {
    assert!(
        Ed25519SignedPayloadSigner::for_transaction(local(), &Rejected, TESTNET)
            .err()
            .unwrap()
            .is(SIG_SPL_004)
    );
}

#[test]
fn provider_signing_failed() {
    let key = local();
    let s = Ed25519SignedPayloadSigner::from_payload(key.clone(), [4]).unwrap();
    key.destroy();
    assert!(s.sign(&tx()).unwrap_err().is(SIG_SPL_005));
}

#[test]
fn payload_append_failure() {
    assert!(
        payload()
            .sign_transaction_xdr(&Rejected)
            .unwrap_err()
            .is(SIG_SPL_007)
    );
}

#[test]
fn payload_serialization_failure() {
    assert!(
        payload()
            .sign_transaction_xdr(&NoEncoding)
            .unwrap_err()
            .is(SIG_SPL_008)
    );
}

#[test]
fn exposes_p_strkey() {
    let key = payload().signer_key().to_string();
    assert!(StrKeyType::SignedPayload.validate(&key));
}

#[test]
fn bounds_signature_payload_depth() {
    assert!(
        local()
            .sign_envelope(&deep(), TESTNET)
            .unwrap_err()
            .is(HLP_XDR_09)
    );
}

#[test]
fn atomically_rejects_signature_overflow() {
    let envelope = TransactionV1Envelope {
        signatures: vec![DecoratedSignature::default(); 20].try_into().unwrap(),
        ..Default::default()
    };
    let full = TransactionEnvelope::Tx(envelope);
    assert!(local().sign_envelope(&full, TESTNET).is_err());
    assert_eq!(signatures(&full).len(), 20);
}

#[test]
fn v0_digest_and_signatures() {
    let e = TransactionEnvelope::TxV0(Default::default());
    let signed = local().sign_envelope(&e, TESTNET).unwrap();
    assert_eq!(
        transaction_hash(&e, TESTNET).unwrap(),
        e.hash(hash(TESTNET)).unwrap()
    );
    assert_eq!(signatures(&signed).len(), 1);
}

#[test]
fn fee_bump_digest_and_signatures() {
    let e = TransactionEnvelope::TxFeeBump(Default::default());
    let signed = local().sign_envelope(&e, TESTNET).unwrap();
    assert_eq!(
        transaction_hash(&e, TESTNET).unwrap(),
        e.hash(hash(TESTNET)).unwrap()
    );
    assert_eq!(signatures(&signed).len(), 1);
}
#[test]
fn signing_preimage_xdr_after_destroy() {
    let signer = hash_x();
    signer.destroy();
    assert!(
        signer
            .sign_transaction_xdr(&tx())
            .unwrap_err()
            .is(SIG_HSX_003)
    );
}

#[test]
fn signing_payload_xdr_after_destroy() {
    let signer = local();
    let adapter = Ed25519SignedPayloadSigner::from_payload(signer.clone(), [9]).unwrap();
    signer.destroy();
    assert!(
        adapter
            .sign_transaction_xdr(&tx())
            .unwrap_err()
            .is(SIG_SPL_005)
    );
}

#[test]
fn local_signer_skips_source_credentials() {
    let e = SorobanAuthorizationEntry::default();
    assert_eq!(local().authorize_entry(&e, 10, TESTNET, None).unwrap(), e);
}

#[test]
fn malformed_adapter_public_key() {
    let e = ExternalRawSigner::new("GINVALID", |_| unreachable!())
        .err()
        .unwrap();
    assert!(e.is(SIG_SPL_003))
}

#[test]
fn absent_signature_rejected_by_adapter() {
    let adapter = ExternalRawSigner::new(&local().public_key().to_string(), |_| Ok(None)).unwrap();
    let signer = Ed25519SignedPayloadSigner::from_payload(adapter, b"payload").unwrap();
    assert!(signer.sign(&tx()).unwrap_err().is(SIG_SPL_012))
}

#[test]
fn invalid_external_signature_does_not_mutate_envelope() {
    let adapter =
        ExternalRawSigner::new(&local().public_key().to_string(), |_| Ok(Some(vec![0; 65])))
            .unwrap();
    let signer = Ed25519SignedPayloadSigner::from_payload(adapter, b"payload").unwrap();
    let original = tx();
    let before = original.clone();
    let error = signer.sign(&original).unwrap_err();
    assert!(error.is(SIG_SPL_006));
    assert_eq!(error.data().unwrap()["length"], 65);
    assert_eq!(original, before)
}

#[test]
fn external_signature_matches_local_signature() {
    let adapter = ExternalRawSigner::new(&local().public_key().to_string(), |data| {
        local().sign(data).map(|signature| Some(signature.to_vec()))
    })
    .unwrap();
    let signer = Ed25519SignedPayloadSigner::from_payload(adapter, [9]).unwrap();
    assert_eq!(signer.sign(&tx()).unwrap(), payload().sign(&tx()).unwrap())
}

#[test]
fn external_signing_error() {
    let adapter = ExternalRawSigner::new(&local().public_key().to_string(), |_| {
        Err(GEN_000.error("Device offline"))
    })
    .unwrap();
    let signer = Ed25519SignedPayloadSigner::from_payload(adapter, [9]).unwrap();
    assert!(signer.sign(&tx()).unwrap_err().is(SIG_SPL_005))
}

#[test]
fn malformed_extra_signer_arm_fails_at_decode() {
    let mut raw = wire::encode(&PreconditionsV2 {
        extra_signers: vec![SignerKey::HashX(Uint256([1; 32]))].try_into().unwrap(),
        ..Default::default()
    })
    .unwrap();
    let offset = raw.len() - 36;
    raw[offset..offset + 4].copy_from_slice(&999_i32.to_be_bytes());
    assert!(
        wire::decode::<PreconditionsV2>(raw)
            .unwrap_err()
            .is(HLP_XDR_09)
    )
}

#[test]
fn hash_x_key_has_a_fixed_xdr_width() {
    let signer = HashXSigner::from_preimage([5; 64]).unwrap();
    let key = signer.signer_key();
    assert_eq!(key, SignerKey::HashX(Uint256(signer.hash())));
    assert_eq!(key.to_string().parse::<SignerKey>().unwrap(), key)
}

#[test]
fn digest_derivation_is_total_on_supported_preimages() {
    let signer = HashXSigner::from_preimage([]).unwrap();
    let digest: [u8; 32] = signer.hash();
    assert_eq!(digest, hash([]));
    assert_eq!(digest.len(), 32)
}

#[test]
fn random_signer_owns_a_validated_hash_key() {
    let signer = HashXSigner::generate_random().unwrap();
    let key = signer
        .signer_key()
        .to_string()
        .parse::<SignerKey>()
        .unwrap();
    assert_eq!(key, SignerKey::HashX(Uint256(signer.hash())))
}

#[test]
fn preauth_keys_cannot_hold_undersized_digests() {
    let signer = PreAuthorizedTransactionSigner::from_hash([8; 32]).unwrap();
    let key = signer.signer_key();
    assert_eq!(key, SignerKey::PreAuthTx(Uint256([8; 32])));
    assert_eq!(key.to_string().parse::<SignerKey>().unwrap(), key)
}

#[test]
fn payload_bounded_before_key_creation() {
    let bytes = [9; 65];
    let e = Ed25519SignedPayloadSigner::from_payload(local(), bytes)
        .err()
        .unwrap();
    assert!(e.is(SIG_SPL_001));
    assert!(BytesM::<64>::try_from(bytes.as_slice()).is_err())
}

#[test]
fn signed_payload_keys_support_maximum_wire_length() {
    let signer = Ed25519SignedPayloadSigner::from_payload(local(), [0; 64]).unwrap();
    let key = signer.signer_key();
    let encoded = key.to_string();
    assert!(encoded.starts_with('P'));
    assert_eq!(encoded.parse::<SignerKey>().unwrap(), key)
}
