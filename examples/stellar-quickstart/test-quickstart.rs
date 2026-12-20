use colibri_examples::ExampleResult;
use colibri_examples_stellar_quickstart::{image_tag, unique_name};
use stellar_colibri_testkit::{QuickstartOptions, StellarQuickstart};
use tokio::process::Command;

#[tokio::main]
async fn main() -> ExampleResult {
    // One disposable network per suite. Let Docker allocate the host port.
    let mut quickstart = StellarQuickstart::with_options(QuickstartOptions {
        container_name: unique_name(),
        container_image_version: image_tag(),
        ..Default::default()
    })?;
    if std::env::args().any(|a| a == "--cached") {
        quickstart.start_without_pull().await?;
    } else {
        quickstart.start().await?;
    }

    // Pass the discovered endpoints to both Rust tests in the child process.
    let result: ExampleResult = async {
        let details = quickstart.get_network_configuration().await?;
        let mut tests = Command::new("cargo")
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .args([
                "test",
                "--locked",
                "--test",
                "quickstart",
                "--",
                "--ignored",
                "--nocapture",
            ])
            .env(
                "COLIBRI_QUICKSTART_NETWORK",
                serde_json::to_string(&details)?,
            )
            .kill_on_drop(true)
            .spawn()?;
        tokio::select! {
            status = tests.wait() => {
                if !status?.success() {
                    return Err("The Quickstart suite failed".into());
                }
            }
            _ = tokio::signal::ctrl_c() => {
                tests.kill().await?;
                return Err("Test run interrupted".into());
            }
        }
        Ok(())
    }
    .await;

    // Always remove the disposable container, even after an assertion or stop failure.
    println!("Cleaning up {}…", quickstart.options().container_name);
    let stopped = quickstart.stop().await;
    quickstart.destroy().await?;
    stopped?;
    result
}
