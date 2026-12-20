use colibri::{
    EventFilter, EventType, Result, RpcClient, RpcStreamer, async_trait,
    event::sac,
    network::MAINNET,
    rpc::RpcTransport,
    streamer::{StartOptions, StreamConfig},
};
use serde_json::{Value, json};
struct Captured(Value);
#[async_trait]
impl RpcTransport for Captured {
    async fn request(&self, method: &str, params: Value) -> Result<Value> {
        assert_eq!(method, "getLedgers");
        assert_eq!(params["startLedger"], 60_044_284);
        Ok(json!({"ledgers":[self.0]}))
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let ledger = std::fs::read(
        std::env::args()
            .nth(1)
            .expect("supply the captured 60044284 ledger"),
    )?;
    let fixture: Value = serde_json::from_slice(&ledger)?;
    let rpc = RpcClient::with_transport(Captured(fixture));
    let config = StreamConfig {
        passphrase: Some(MAINNET.into()),
        ..StreamConfig::from(rpc.clone()).with_archive(rpc)
    };
    let id = "CAS3J7GYLGXMF6TDJBBYYSE3HQ6BBSMLNUQ34T6TZMYMW2EVH34XOWMA".parse()?;
    let filter = EventFilter::new()
        .of_type(EventType::Contract)
        .contract(id)
        .topic(sac::TransferEvent::to_topic_filter(&[])?);
    let stream = RpcStreamer::event(config, vec![filter])?;
    let mut received = 0;
    stream
        .start_archive(StartOptions::range(60_044_284, 60_044_284), |event| {
            received += 1;
            async move {
                sac::TransferEvent::from_event(&event)?;
                Ok(())
            }
        })
        .await?;
    assert_eq!(received, 45);
    assert_eq!(stream.next_ledger(), Some(60_044_285));
    println!("{received} XLM transfers");
    Ok(())
}
