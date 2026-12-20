//! Configuration shared by the reusable container commands.
use colibri_examples::ExampleResult;
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
};
use stellar_colibri_testkit::{
    LogLevel, ManagedContainer, NetworkDetails, QuickstartOptions, QuickstartService,
    StellarQuickstart, image_tags,
};

fn state_directory() -> PathBuf {
    env::var_os("COLIBRI_QUICKSTART_STATE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".local"))
}

#[derive(Serialize, Deserialize)]
pub struct Saved {
    name: String,
    tag: String,
    pub owner: ManagedContainer,
}

impl Saved {
    pub fn read() -> ExampleResult<Option<Self>> {
        match fs::read(state_directory().join("owner.json")) {
            Ok(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
    pub fn existing() -> ExampleResult<Self> {
        Self::read()?.ok_or_else(|| "Run cargo run --locked --bin start-quickstart first.".into())
    }
    pub fn options(&self) -> QuickstartOptions {
        options(self.name.clone(), self.tag.clone())
    }
    pub fn save(q: &StellarQuickstart) -> ExampleResult {
        let saved = Self {
            name: q.options().container_name.clone(),
            tag: q.options().container_image_version.clone(),
            owner: q
                .owner_handle()
                .ok_or("No container ownership handle")?
                .clone(),
        };
        let dir = state_directory();
        fs::create_dir_all(&dir)?;
        let mut record = tempfile::NamedTempFile::new_in(&dir)?;
        serde_json::to_writer(&mut record, &saved)?;
        record.flush()?;
        record.persist_noclobber(dir.join("owner.json"))?;
        Ok(())
    }
    pub fn forget(self) -> ExampleResult {
        if Self::existing()?.owner != self.owner {
            return Err("Another process replaced the local container record".into());
        }
        fs::remove_file(state_directory().join("owner.json"))?;
        Ok(())
    }
}

pub fn unique_name() -> String {
    let nonce = hex::encode(&stellar_colibri::generate_random_salt()[..8]);
    format!("colibri-example-{nonce}")
}

pub fn image_tag() -> String {
    env::var("COLIBRI_QUICKSTART_IMAGE").unwrap_or_else(|_| image_tags::LATEST.to_owned())
}

pub fn options(name: String, tag: String) -> QuickstartOptions {
    use QuickstartService::*;
    let logs = env::args().any(|a| a == "--logs");
    QuickstartOptions {
        container_name: name,
        container_image_version: tag,
        enabled_services: vec![Core, Horizon, Rpc, Lab, Galexie],
        emit_container_logs: logs,
        log_level: if logs {
            LogLevel::Debug
        } else {
            LogLevel::Info
        },
        ..Default::default()
    }
}

pub fn print_links(details: &NetworkDetails) -> ExampleResult {
    println!("Local network {}", details.network_passphrase);
    for (service, url) in [
        ("RPC", &details.rpc_url),
        ("Horizon", &details.horizon_url),
        ("Friendbot", &details.friendbot_url),
        ("Lab", &details.lab_url),
        ("Transactions", &details.transactions_explorer_url),
        ("Ledger metadata", &details.ledger_meta_url),
    ] {
        if let Some(url) = url {
            println!("{service:<16} {url}");
        }
    }
    let json = serde_json::to_string(details)?.replace('\'', "'\\''");
    println!("To run other lessons on this network, copy this line into your shell");
    println!("export COLIBRI_QUICKSTART_NETWORK='{json}'");
    Ok(())
}
