use colibri_examples::ExampleResult;
use colibri_examples_stellar_quickstart::{Saved, print_links};
use stellar_colibri_testkit::StellarQuickstart;

#[tokio::main]
async fn main() -> ExampleResult {
    // Only the matching owner may restart this container.
    let saved = Saved::existing()?;
    let mut quickstart = StellarQuickstart::with_options(saved.options())?;
    quickstart.reopen_managed(&saved.owner).await?;

    // Wait for services to recover, then publish updated port mappings.
    println!("Restarting {}…", quickstart.get_container()?);
    quickstart.restart().await?;
    let network = quickstart.get_network_configuration().await?;
    print_links(&network)
}
