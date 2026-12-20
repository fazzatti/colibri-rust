mod deploy;
use colibri_examples::{ExampleResult, funded_account, network};
use stellar_colibri::{
    Assembly, Client, ScVal, Signers, TransactionBuilder, TransactionConfig, TransactionFee,
    processes::envelope_signing_requirements,
    resources::{
        Adjustment, ResourcePaddingRequest, calculate_resource_padding,
        get_network_resource_settings,
    },
    send_transaction, sign_envelope, simulate_transaction, transaction,
};

#[tokio::main]
async fn main() -> ExampleResult {
    let client = Client::new(network()?)?;
    let deployer = funded_account(&client).await?;
    let config = TransactionConfig::signed_by(&deployer).timeout(120);
    let counter = deploy::counter(&client, &config).await?;

    // Start with a single unsigned operation. Keep the total limit through both build and assembly.
    let increment = counter.call("increment", vec![ScVal::U32(1)])?.operation();
    let fee = TransactionFee::Max(1_000_000);
    let builder = TransactionBuilder::new(deployer.public_key())
        .operation(increment)
        .fee(fee)
        .timeout(120);
    let unsigned = client.build(&builder).await?;

    // The calculator needs the final simulation. This counter needs neither restoration nor auth entries.
    let simulation = simulate_transaction(&unsigned, client.rpc()).await?;
    if simulation.needs_restore() {
        return Err("Restore archived entries before calculating padding".into());
    }
    if !simulation.auth().is_empty() {
        return Err("Resolve authorization and obtain its final simulation first".into());
    }
    let data = &simulation.transaction_data;
    println!("Simulated instructions {}", data.resources.instructions);
    println!(
        "Simulated disk-read bytes {}",
        data.resources.disk_read_bytes
    );
    println!("Simulated write bytes {}", data.resources.write_bytes);
    println!("Simulated resource fee {} stroops", data.resource_fee);

    // Fetch current limits and metering rates from the same network as the simulation.
    let settings = get_network_resource_settings(client.rpc()).await?;
    if settings.network_passphrase != client.passphrase() {
        return Err("Simulation and resource settings must use the same network".into());
    }

    // Compute the non-refundable increase and add a separate refundable allowance.
    let request = ResourcePaddingRequest {
        instructions: Adjustment::Percent(10.0),
        write_bytes: Adjustment::Amount(10),
        refundable_fee: Adjustment::Amount(5_000),
        ..Default::default()
    };
    let quote =
        calculate_resource_padding(Some(data), simulation.latest_ledger, &settings, request)?;
    println!("Concrete padding {:?}", quote.padding);
    println!("Additional fees in stroops {:?}", quote.breakdown);
    println!(
        "Simulation ledger {} and settings ledger {}",
        quote.simulation_ledger, quote.settings_ledger
    );
    println!("Settings protocol {}", quote.protocol_version);

    // Assembly updates the footprint, limits and bid. Signing anything earlier would cover the wrong bytes.
    let assembly = Assembly {
        data: Some(simulation.transaction_data),
        transaction_fee: Some(fee),
        resources: Some(quote.padding),
        ..Default::default()
    };
    let prepared = assembly.assemble(&unsigned)?;
    println!(
        "Prepared total bid {} stroops",
        transaction::total_fee(&prepared)
    );

    // Collect signatures for exactly the sources in the prepared envelope.
    let requirements = envelope_signing_requirements(&prepared);
    let signers = Signers::from(deployer);
    let signed = sign_envelope(&prepared, &requirements, &signers, client.passphrase()).await?;

    // Poll for confirmation before reading back the new count.
    println!("Submitting the prepared transaction…");
    let receipt = send_transaction(
        &signed,
        client.rpc(),
        client.passphrase(),
        Default::default(),
    )
    .await?;
    println!("Increment transaction {}", receipt.hash);
    println!(
        "Actual charge {} stroops",
        receipt.response.result_xdr.fee_charged
    );
    let count = counter.read_as::<u32>("count", vec![]).await?;
    println!("Counter after confirmation {count}");
    assert_eq!(count, 1);
    Ok(())
}
