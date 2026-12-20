use colibri_examples::ExampleResult;
use colibri_examples_stellar_quickstart::Saved;
use stellar_colibri_testkit::StellarQuickstart;

#[tokio::main]
async fn main() -> ExampleResult {
    // Recheck the container ID and ownership labels before stopping a reusable network.
    let saved = Saved::existing()?;
    let mut quickstart = StellarQuickstart::with_options(saved.options())?;
    if quickstart.reopen_managed(&saved.owner).await? {
        println!("Stopping {}…", quickstart.get_container()?);
        quickstart.stop().await?;
    }

    // Stopping keeps the container. Explicit destruction also frees anonymous Docker volumes.
    if std::env::args().any(|a| a == "--destroy") {
        quickstart.destroy().await?;
        saved.forget()?;
        println!("Removed the example container and its ownership record.");
    } else {
        println!("Quickstart is stopped. Use start-quickstart to start it again.");
    }
    println!("If you exported the network, run unset COLIBRI_QUICKSTART_NETWORK");
    Ok(())
}
