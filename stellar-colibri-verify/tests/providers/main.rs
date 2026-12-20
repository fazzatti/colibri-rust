use async_trait::async_trait;
use serde_json::{Value, json};
use std::sync::Arc;
use stellar_colibri_verify::{codes::*, *};
#[path = "../../../stellar-colibri/tests/support/mod.rs"]
mod support;
mod target;
use std::{collections::VecDeque, net::IpAddr, sync::Mutex};
use url::Url;
const LIMITS: BuildVerificationLimits = DEFAULT_BUILD_VERIFICATION_LIMITS;
fn input(source: &VerificationSource) -> VerificationSourceProviderInput<'_> {
    VerificationSourceProviderInput {
        source,
        limits: &LIMITS,
        strict: true,
        metadata_url: false,
    }
}
fn response(status: u16, headers: &[(&str, &str)], body: &[u8]) -> SourceHttpResponse {
    SourceHttpResponse {
        status,
        headers: headers
            .iter()
            .map(|(n, v)| (n.to_string(), v.to_string()))
            .collect(),
        bytes: body.to_vec(),
    }
}
fn ok(body: &[u8]) -> SourceHttpResponse {
    response(200, &[], body)
}
fn json_response(body: Value) -> SourceHttpResponse {
    ok(&serde_json::to_vec(&body).unwrap())
}
fn redirect(url: &str) -> SourceHttpResponse {
    response(302, &[("location", url)], b"")
}
#[derive(Default)]
struct Queue {
    responses: Mutex<VecDeque<Result<SourceHttpResponse>>>,
    calls: Mutex<Vec<SourceHttpTransportInput>>,
    addresses: Mutex<VecDeque<Result<Vec<IpAddr>>>>,
    lookups: Mutex<Vec<String>>,
}
impl Queue {
    fn new(rows: impl IntoIterator<Item = SourceHttpResponse>) -> Arc<Self> {
        Arc::new(Self {
            responses: Mutex::new(rows.into_iter().map(Ok).collect()),
            ..Default::default()
        })
    }
    fn call(&self, n: usize) -> SourceHttpTransportInput {
        self.calls.lock().unwrap()[n].clone()
    }
    fn len(&self) -> usize {
        self.calls.lock().unwrap().len()
    }
    fn fail(&self, error: ColibriError) {
        self.responses.lock().unwrap().push_back(Err(error));
    }
    fn client(self: &Arc<Self>) -> PinnedHttpClient {
        PinnedHttpClient {
            address_resolver: self.clone(),
            transport: self.clone(),
            ..Default::default()
        }
    }
    fn provider(self: &Arc<Self>) -> DefaultVerificationSourceProvider {
        DefaultVerificationSourceProvider {
            client: self.client(),
            ..Default::default()
        }
    }
}
#[async_trait]
impl SourceAddressResolver for Queue {
    async fn resolve(&self, host: &str) -> Result<Vec<IpAddr>> {
        self.lookups.lock().unwrap().push(host.into());
        self.addresses
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| Ok(vec!["93.184.216.34".parse().unwrap()]))
    }
}
#[async_trait]
impl SourceHttpTransport for Queue {
    async fn request(&self, input: SourceHttpTransportInput) -> Result<SourceHttpResponse> {
        self.calls.lock().unwrap().push(input);
        self.responses
            .lock()
            .unwrap()
            .pop_front()
            .expect("unexpected download")
    }
}
mod attestations;
mod dns;
mod github;
mod image;
mod local;
mod retrieval;
mod transport;
