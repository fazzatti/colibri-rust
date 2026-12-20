//! Run the real integration tests on one disposable standalone network.
//! Pass --verify-builds for the local SEP-58 network suite instead.
//! Pass --cached to skip pulling. Pass --hold to use the network interactively.
//! The workspace runner passes --test-binary PATH to reuse its instrumented Quickstart target.
use std::{env, error::Error, path::Path, process::ExitCode};
use stellar_colibri_testkit::{QuickstartOptions, StellarQuickstart};
use tokio::process::Command;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

async fn execute(
    owner: &StellarQuickstart,
    hold: bool,
    package: &str,
    binary: Option<&Path>,
    filters: &[String],
) -> Result<ExitCode> {
    let network = owner.get_network_configuration().await?;
    let details = serde_json::to_string(&network)?;
    eprintln!(
        "Quickstart ready at {}",
        network.rpc_url.as_deref().unwrap_or_default()
    );
    if hold {
        println!("export COLIBRI_QUICKSTART_NETWORK='{details}'");
        eprintln!("Press Ctrl-C to destroy the standalone network.");
        tokio::signal::ctrl_c().await?;
        return Ok(ExitCode::SUCCESS);
    }
    let mut tests = if let Some(path) = binary {
        let mut cmd = Command::new(path);
        cmd.current_dir(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join(package),
        );
        cmd
    } else {
        let mut cmd = Command::new("cargo");
        cmd.args([
            "test",
            "--locked",
            "-p",
            package,
            "--test",
            "quickstart",
            "--",
        ]);
        cmd
    };
    let mut child = tests
        .args(["--ignored", "--nocapture"])
        .args(filters)
        .env("COLIBRI_QUICKSTART_NETWORK", details)
        .kill_on_drop(true)
        .spawn()?;
    tokio::select! {
        status = child.wait() => Ok(if status?.success() { ExitCode::SUCCESS } else { ExitCode::FAILURE }),
        interrupted = tokio::signal::ctrl_c() => {
            interrupted?;
            child.kill().await?;
            Ok(ExitCode::FAILURE)
        }
    }
}
#[tokio::main]
async fn main() -> Result<ExitCode> {
    let mut cached = false;
    let mut hold = false;
    let mut package = "stellar-colibri";
    let mut filters = vec![];
    let mut binary = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--cached" => cached = true,
            "--hold" => hold = true,
            "--verify-builds" => package = "stellar-colibri-verify",
            "--test-binary" => {
                let path = args.next().ok_or("Expected a path after --test-binary")?;
                binary = Some(Path::new(&path).canonicalize()?);
            }
            _ => filters.push(arg),
        }
    }
    if !filters.iter().any(|arg| arg.starts_with("--test-threads")) {
        // Bound Friendbot pressure on machines exposing many CPU threads.
        let parallelism = if package == "stellar-colibri-verify" {
            1
        } else {
            4
        };
        filters.push(format!("--test-threads={parallelism}"));
    }
    let options = QuickstartOptions {
        container_name: format!("colibri-rust-e2e-{}", std::process::id()),
        container_image_version: env::var("COLIBRI_QUICKSTART_IMAGE")
            .unwrap_or_else(|_| "v697-b1725.1-testing".into()),
        ..Default::default()
    };
    let mut owner = StellarQuickstart::with_options(options)?;
    eprintln!(
        "Starting {} in {}",
        owner.full_container_image_name(),
        owner.options().container_name
    );
    if cached {
        owner.start_without_pull().await?;
    } else {
        owner.start().await?;
    }
    let result = execute(&owner, hold, package, binary.as_deref(), &filters).await;
    eprintln!("Destroying {}", owner.options().container_name);
    owner.destroy().await?;
    result
}
