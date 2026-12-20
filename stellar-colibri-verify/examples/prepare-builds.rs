//! Download the two build inputs once, verifying their digests before making them visible.
use std::{error::Error, fs, io::Write, path::Path, time::Duration};
use stellar_colibri_verify::sha256_hex;

const BASE: &str = "https://raw.githubusercontent.com/fazzatti/colibri/1fdee8e1fa97210fdc0d58f2f4669af36ba02748/_internal/build-verification/fixtures";
const LIMIT: usize = 20 * 1024 * 1024;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.local/build");
    fs::create_dir_all(&dir)?;
    let manifest: serde_json::Value = serde_json::from_str(include_str!(
        "../../verification/fixtures/build/manifest.json"
    ))?;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(90))
        .build()?;
    for (name, key) in [
        ("upgradeable-source.tar.gz", "sourceSha256"),
        (
            "upgradeable-network-required-source.tar",
            "networkProbeSourceSha256",
        ),
    ] {
        let path = dir.join(name);
        let expected = manifest[key].as_str().ok_or("missing fixture digest")?;
        if let Ok(bytes) = fs::read(&path) {
            if sha256_hex(&bytes) != expected {
                return Err(format!(
                    "Checksum mismatch for {}. Inspect it before moving it aside and retrying.",
                    path.display()
                )
                .into());
            }
            println!("Verified cached {name}");
            continue;
        }
        println!("Downloading {name}");
        let mut response = client
            .get(format!("{BASE}/{name}"))
            .send()
            .await?
            .error_for_status()?;
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await? {
            if chunk.len() > LIMIT - bytes.len() {
                return Err(format!("Unexpected size for {name}").into());
            }
            bytes.extend_from_slice(&chunk);
        }
        if sha256_hex(&bytes) != expected {
            return Err(format!("Checksum mismatch for {name}").into());
        }
        let mut file = tempfile::NamedTempFile::new_in(&dir)?;
        file.write_all(&bytes)?;
        file.persist_noclobber(path)?;
        println!("Verified {name} ({} bytes)", bytes.len());
    }
    Ok(())
}
