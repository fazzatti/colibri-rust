use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use colibri_examples::{ExampleResult, network};
use p256::ecdsa::{Signature, SigningKey, signature::Signer};
use p256::elliptic_curve::Generate;
use stellar_colibri::{
    Client, auth, hash, values,
    webauth::{ContractAuth, Sep45Credentials, Sep45Request, WebAuthClient, WebAuthOptions},
};

#[path = "deploy-testnet.rs"]
mod deployment;

#[tokio::main]
async fn main() -> ExampleResult {
    // Create a disposable software P-256 key. A production passkey stays in its authenticator.
    let key = SigningKey::generate();
    let public_key = key.verifying_key().to_sec1_point(false);

    // Deploy both contracts and start a one-use, loopback-only SEP-45 anchor.
    let client = Client::new(network()?)?;
    let (account, anchor) = deployment::deploy(&client, public_key.as_bytes()).await?;
    println!("Contract account {account}");
    let settings = WebAuthOptions {
        allow_http: Some(true),
        ..(&client).into()
    };
    let web = WebAuthClient::from_domain(&anchor.home, settings).await?;

    // Authorize the verified invocation for this network and ledger window.
    let key = &key;
    let authorize = ContractAuth::custom(move |entry, context| async move {
        let until = context.valid_until_ledger_seq;
        let digest = auth::authorization_hash(&entry, until, &context.network_passphrase)?;
        let challenge = URL_SAFE_NO_PAD.encode(digest);

        // Encode the exact client data consumed by the teaching contract. The
        // presence and verification bits here are simulated, with a zero counter.
        let client_data = format!(
            r#"{{"type":"webauthn.get","challenge":"{challenge}","origin":"https://colibri.test","crossOrigin":false}}"#
        );
        let mut authenticator_data = [0u8; 37];
        authenticator_data[..32].copy_from_slice(&hash("colibri.test"));
        authenticator_data[32] = 0x05;

        // Sign the authenticator bytes and client data hash with RustCrypto.
        let payload = [authenticator_data.as_slice(), &hash(client_data.as_bytes())].concat();
        let signature: Signature = key.sign(&payload);
        let signature = signature.normalize_s();
        let assertion = values::record([
            ("authenticator_data", values::bytes(authenticator_data)?),
            ("client_data_json", values::bytes(client_data.as_bytes())?),
            ("signature", values::bytes(signature.to_bytes())?),
        ])?;
        auth::with_signature(&entry, until, None, assertion)
    });

    // Colibri verifies the challenge, simulates the signed authorizations and submits them.
    let request = Sep45Request::new(account.clone());
    let token = web
        .sep45()?
        .authenticate(&request, &Sep45Credentials::new(authorize))
        .await?;
    assert_eq!(token.subject(), Some(account.to_string().as_str()));
    println!("Authenticated {account} via SEP-45");
    if let Some(value) = token.expires_at() {
        println!("Expires {value}");
    }
    anchor.close().await;
    Ok(())
}
