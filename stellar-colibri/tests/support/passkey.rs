//! Test-only passkey matching the pinned passkey-account Wasm fixture.
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use p256::ecdsa::{Signature, SigningKey, signature::Signer};
use p256::elliptic_curve::Generate;
use stellar_colibri::{
    Result, auth, hash, values,
    webauth::ContractAuthContext,
    xdr::{ScVal, SorobanAuthorizationEntry},
};

pub struct Assertion {
    pub authenticator: [u8; 37],
    pub client: Vec<u8>,
    pub signature: [u8; 64],
}
impl Assertion {
    pub fn signed_data(&self) -> Vec<u8> {
        [self.authenticator.as_slice(), &hash(&self.client)].concat()
    }
    pub fn payload(&self) -> Result<ScVal> {
        values::record([
            ("authenticator_data", values::bytes(self.authenticator)?),
            ("client_data_json", values::bytes(&self.client)?),
            ("signature", values::bytes(self.signature)?),
        ])
    }
    pub fn attach(
        &self,
        entry: &SorobanAuthorizationEntry,
        ctx: &ContractAuthContext,
    ) -> Result<SorobanAuthorizationEntry> {
        auth::with_signature(entry, ctx.valid_until_ledger_seq, None, self.payload()?)
    }
}

pub fn normalize(bytes: &[u8]) -> std::result::Result<[u8; 64], p256::ecdsa::Error> {
    let signature = if bytes.len() == 64 {
        Signature::from_slice(bytes)?
    } else {
        Signature::from_der(bytes)?
    };
    Ok(signature.normalize_s().to_bytes().into())
}

#[derive(Clone)]
pub struct Passkey(pub SigningKey);
impl Passkey {
    pub fn generate() -> Self {
        Self(SigningKey::generate())
    }
    pub fn public_key(&self) -> Vec<u8> {
        self.0
            .verifying_key()
            .to_sec1_point(false)
            .as_bytes()
            .to_vec()
    }
    pub fn assertion(
        &self,
        entry: &SorobanAuthorizationEntry,
        ctx: &ContractAuthContext,
    ) -> Result<Assertion> {
        let payload =
            auth::authorization_hash(entry, ctx.valid_until_ledger_seq, &ctx.network_passphrase)?;
        let challenge = URL_SAFE_NO_PAD.encode(payload);
        let client=format!(r#"{{"type":"webauthn.get","challenge":"{challenge}","origin":"https://colibri.test","crossOrigin":false}}"#).into_bytes();
        let mut authenticator = [0; 37];
        authenticator[..32].copy_from_slice(&hash("colibri.test"));
        authenticator[32] = 5;
        let mut result = Assertion {
            authenticator,
            client,
            signature: [0; 64],
        };
        let signature: Signature = self.0.sign(&result.signed_data());
        result.signature = normalize(&signature.to_bytes()).unwrap();
        Ok(result)
    }
    pub fn authorize(
        &self,
        entry: &SorobanAuthorizationEntry,
        ctx: &ContractAuthContext,
    ) -> Result<SorobanAuthorizationEntry> {
        self.assertion(entry, ctx)?.attach(entry, ctx)
    }
}
