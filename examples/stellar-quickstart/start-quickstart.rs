use colibri_examples::ExampleResult;
use colibri_examples_stellar_quickstart::{Saved, image_tag, options, print_links, unique_name};
use stellar_colibri_testkit::StellarQuickstart;

#[tokio::main]
async fn main() -> ExampleResult {
    // Each checkout remembers a unique container. Reopen it without replacing a stopped instance.
    let saved = Saved::read()?;
    let config = match &saved {
        Some(saved) => saved.options(),
        None => options(unique_name(), image_tag()),
    };
    let mut quickstart = StellarQuickstart::with_options(config)?;
    println!(
        "Using {} for {}",
        quickstart.full_container_image_name(),
        quickstart.options().container_name
    );
    if let Some(saved) = saved {
        if !quickstart.reopen_managed(&saved.owner).await? {
            println!("Starting the stopped container…");
            quickstart.restart().await?;
        }
    } else {
        // By default the testkit pulls the selected image, then waits for all services.
        if std::env::args().any(|a| a == "--cached") {
            quickstart.start_without_pull().await?;
        } else {
            quickstart.start().await?;
        }

        // Keep the owner reference so a later invocation can restart or destroy this exact ID.
        if let Err(error) = Saved::save(&quickstart) {
            quickstart.destroy().await?;
            return Err(error);
        }
    }

    // Docker assigns a free port. Discover the endpoints before handing them to another process.
    let details = quickstart.get_network_configuration().await?;
    details
        .check_readiness(&stellar_colibri::http::HttpClient::new()?)
        .await?;
    print_links(&details)?;
    println!("Quickstart will stay running. Try cargo run --locked --bin run-transactions");
    println!("Clean up with cargo run --locked --bin stop-quickstart -- --destroy");
    Ok(())
}
