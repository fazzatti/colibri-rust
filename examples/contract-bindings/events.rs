use colibri_examples::{ExampleResult, funded_account, network};
use example_counter::{
    Counter,
    colibri::{Client, DeployOptions, Event, Symbol, TransactionConfig},
    events::{CountChanged, CountChangedTopics},
};
use serde_json::json;

#[tokio::main]
async fn main() -> ExampleResult {
    let client = Client::new(network()?)?;
    let deployer = funded_account(&client).await?;
    let config = TransactionConfig::signed_by(&deployer).timeout(120);
    let mut counter = Counter::from_wasm(client.clone(), include_bytes!("contract/counter.wasm"))?;
    println!("Uploading and deploying the counter…");
    counter.upload_wasm(config.clone()).await?;
    counter
        .deploy(config.clone(), DeployOptions::default())
        .await?;

    // Only indexed event fields are available as generated filter options.
    let topics = CountChangedTopics {
        action: Some(Symbol::new("increment")?),
    };
    let filter = topics.filter(&counter)?.to_raw_event_filter()?;
    println!("RPC event filter {}", serde_json::to_string(&filter)?);

    // Submit once. The confirmed ledger provides a lower bound for the event query.
    let invocation = counter.increment(5).invoke(config).await?;
    let receipt = invocation.submission;
    let query =
        json!({"startLedger":receipt.ledger, "filters":[filter], "pagination":{"limit":10}});
    let response = client.rpc().request("getEvents", query).await?;

    // Indexing may lag confirmation. Retry the query only, since a second increment would change the count.
    let rows = response["events"].as_array().ok_or("Missing event array")?;
    let occurrence = rows
        .iter()
        .find(|row| row["txHash"] == receipt.hash)
        .ok_or_else(|| {
            format!(
                "Retry the event query for confirmed transaction {}",
                receipt.hash
            )
        })?;

    // The generated decoder checks the emitting contract, topics and field types.
    let event = Event::from_json(occurrence.clone())?;
    let changed = CountChanged::from_event(&counter, &event)?;
    println!(
        "Action {} changed the count from {} to {}",
        changed.action.as_str(),
        changed.old_count,
        changed.new_count
    );
    println!("Ledger {} transaction {}", event.ledger, event.tx_hash);
    assert_eq!((changed.old_count, changed.new_count), (0, 5));
    Ok(())
}
