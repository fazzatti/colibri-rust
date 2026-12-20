#[path = "../support/mod.rs"]
mod support;
use serde_json::{Value, json};
use std::time::Duration;
use stellar_colibri::{
    Client, NetworkConfig, Result, RpcClient, async_trait,
    error::codes::*,
    http::{self, HttpClient, Request, Response, Url},
    network::Endpoints,
    rpc::{self, HttpRpc, RpcTransport},
    strkey::account_id,
};
use support::{Http, Rpc, account, batch};

async fn server(reply: &'static [u8]) -> Url {
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut data = [0; 4096];
        let read = stream.read(&mut data).await.unwrap();
        assert!(read > 0);
        stream.write_all(reply).await.unwrap();
        stream.shutdown().await.unwrap();
    });
    format!("http://{addr}").parse().unwrap()
}
fn url() -> Url {
    "https://example.test/rpc".parse().unwrap()
}
fn rpc_with(replies: impl IntoIterator<Item = Response>) -> RpcClient {
    RpcClient::with_transport(HttpRpc::new(url(), Http::new(replies).http()))
}
mod auth;
mod funding;
mod transport_layer;
