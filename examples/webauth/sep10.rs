use colibri_examples::ExampleResult;
use colibri_examples_webauth::LocalAnchor;
use stellar_colibri::{
    Client, LocalSigner, NetworkConfig, Result, async_trait,
    http::{HttpClient, Request, Response, Transport, header},
    webauth::{Sep10Credentials, Sep10Request, WebAuthClient, WebAuthOptions},
};

// This test anchor needs a broad Accept header on its discovery endpoint.
// Keep the adjustment scoped to the anchor's own HTTP transport.
struct AnchorHttp(HttpClient);

#[async_trait]
impl Transport for AnchorHttp {
    async fn send(&self, mut request: Request) -> Result<Response> {
        if request.url.host_str() == Some("testanchor.stellar.org") {
            request
                .headers
                .insert(header::ACCEPT, header::HeaderValue::from_static("*/*"));
        }
        self.0.send(request).await
    }
}

#[tokio::main]
async fn main() -> ExampleResult {
    // A SEP-10 challenge proves control of a key. The account can be unfunded.
    let wallet = LocalSigner::generate_random();
    let network = NetworkConfig::testnet();
    println!("Signing in as {}", wallet.public_key());

    // The optional loopback fixture keeps this lesson usable without a public anchor.
    let mut options = WebAuthOptions::with_http(
        network.clone(),
        HttpClient::with_transport(AnchorHttp(HttpClient::new()?)),
    );
    let local = if std::env::args().any(|arg| arg == "--local") {
        options.allow_http = Some(true);
        Some(LocalAnchor::classic(Client::new(network)?).await?)
    } else {
        None
    };
    let domain = local
        .as_ref()
        .map_or("testanchor.stellar.org", |anchor| anchor.home.as_str());

    // Discover the signing key and challenge endpoint, then select SEP-10 explicitly.
    println!("Discovering {domain}…");
    let client = WebAuthClient::from_domain(domain, options).await?;
    println!(
        "Selected {:?}",
        client.protocol_for(&wallet.public_key().to_string())?
    );
    let request = Sep10Request::new(wallet.public_key());
    let token = client
        .sep10()?
        .authenticate(&request, &Sep10Credentials::new(&wallet))
        .await?;

    // Display selected claims only. The bearer credential must stay private.
    println!(
        "Authenticated via {:?}",
        token.protocol().ok_or("Missing protocol")?
    );
    if let Some(value) = token.subject() {
        println!("Subject {value}");
    }
    if let Some(value) = token.issuer() {
        println!("Issuer {value}");
    }
    if let Some(value) = token.home_domain() {
        println!("Home domain {value}");
    }
    if let Some(value) = token.expires_at() {
        println!("Expires {value}");
    }
    assert_eq!(
        token.subject(),
        Some(wallet.public_key().to_string().as_str())
    );
    Ok(())
}
