use super::*;
use p256::ecdsa::{Signature, signature::Verifier};
use passkey::{Passkey, normalize};
use stellar_colibri::hash;
fn ctx() -> ContractAuthContext {
    ContractAuthContext {
        valid_until_ledger_seq: 106,
        network_passphrase: TESTNET.into(),
    }
}
fn scalar_pair() -> [u8; 64] {
    let mut raw = [0; 64];
    raw[31] = 1;
    raw[63] = 1;
    raw
}

#[test]
fn accepts_compact_signature() {
    let raw = scalar_pair();
    assert_eq!(normalize(&raw).unwrap(), raw);
}

#[test]
fn accepts_valid_der() {
    let raw = scalar_pair();
    let der = Signature::from_slice(&raw).unwrap().to_der();
    assert_eq!(normalize(der.as_bytes()).unwrap(), raw);
}

#[test]
fn canonicalizes_high_s_using_the_p256_library() {
    let mut raw = scalar_pair();
    raw[32..].copy_from_slice(
        &hex::decode("ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632550").unwrap(),
    );
    assert_eq!(normalize(&raw).unwrap(), scalar_pair());
}

#[test]
fn rejects_empty_signature() {
    assert!(normalize(&[]).is_err());
}

#[test]
fn rejects_non_sequence_tag() {
    assert!(normalize(&[0x31, 0]).is_err());
}

#[test]
fn rejects_bad_sequence_length() {
    assert!(normalize(&[0x30, 0x80]).is_err());
}

#[test]
fn rejects_empty_integer() {
    assert!(normalize(&[0x30, 5, 2, 0, 2, 1, 1]).is_err());
}

#[test]
fn rejects_missing_second_integer() {
    assert!(normalize(&[0x30, 3, 2, 1, 1]).is_err());
}

#[test]
fn rejects_trailing_der_bytes() {
    assert!(normalize(&[0x30, 6, 2, 1, 1, 2, 1, 1, 1]).is_err());
}

#[test]
fn rejects_truncated_long_length() {
    assert!(normalize(&[0x30, 0x82, 0]).is_err());
}

#[test]
fn rejects_invalid_scalar() {
    assert!(normalize(&[0; 64]).is_err());
}

#[test]
fn uncompressed_public_key_is_an_independent_copy() {
    let p = Passkey::generate();
    let mut bytes = p.public_key();
    assert_eq!(bytes.len(), 65);
    bytes[0] = 0;
    assert_eq!(p.public_key()[0], 4);
}

#[test]
fn verifies_webauthn_shaped_assertion() -> Result<()> {
    let p = Passkey::generate();
    let entry = pair().remove(0);
    let a = p.assertion(&entry, &ctx())?;
    assert_eq!(a.authenticator.len(), 37);
    assert_eq!(a.authenticator[..32], hash("colibri.test"));
    assert_eq!(a.authenticator[32], 0x05);
    let client: Value = serde_json::from_slice(&a.client).unwrap();
    assert_eq!(client["origin"], "https://colibri.test");
    assert_eq!(client["type"], "webauthn.get");
    assert_eq!(client["crossOrigin"], false);
    assert_eq!(
        client["challenge"],
        URL_SAFE_NO_PAD.encode(auth::authorization_hash(&entry, 106, TESTNET)?)
    );
    let signature = Signature::from_slice(&a.signature).unwrap();
    p.0.verifying_key()
        .verify(&a.signed_data(), &signature)
        .unwrap();
    Ok(())
}

#[test]
fn attaches_canonical_record_preserving_the_input() -> Result<()> {
    let p = Passkey::generate();
    let entry = pair().remove(0);
    let a = p.assertion(&entry, &ctx())?;
    let signed = p.authorize(&entry, &ctx())?;
    let fields = values::map_ref(&auth::address_credentials(&signed).unwrap().signature)?;
    assert_eq!(fields.len(), 3);
    assert_eq!(
        values::bytes_ref(values::record_field(fields, "authenticator_data")?)?,
        a.authenticator
    );
    assert_eq!(
        values::bytes_ref(values::record_field(fields, "client_data_json")?)?,
        a.client
    );
    assert_eq!(
        values::bytes_ref(values::record_field(fields, "signature")?)?,
        a.signature
    );
    assert_eq!(
        auth::address_credentials(&entry).unwrap().signature,
        ScVal::Void
    );
    Ok(())
}

#[test]
fn binds_entry_nonce() -> Result<()> {
    let p = Passkey::generate();
    let mut entry = pair().remove(0);
    let a = p.assertion(&entry, &ctx())?;
    creds(&mut entry).nonce += 1;
    let b = p.assertion(&entry, &ctx())?;
    assert_ne!(a.client, b.client);
    Ok(())
}

#[test]
fn binds_expiration() -> Result<()> {
    let p = Passkey::generate();
    let entry = pair().remove(0);
    let a = p.assertion(&entry, &ctx())?;
    let b = p.assertion(
        &entry,
        &ContractAuthContext {
            valid_until_ledger_seq: 107,
            ..ctx()
        },
    )?;
    assert_ne!(a.client, b.client);
    Ok(())
}

#[test]
fn binds_network() -> Result<()> {
    let p = Passkey::generate();
    let entry = pair().remove(0);
    let a = p.assertion(&entry, &ctx())?;
    let b = p.assertion(
        &entry,
        &ContractAuthContext {
            network_passphrase: "Other".into(),
            ..ctx()
        },
    )?;
    assert_ne!(a.client, b.client);
    Ok(())
}
