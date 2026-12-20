#[path = "../support/mod.rs"]
mod support;
use serde_json::{Value, json};
use stellar_colibri::{
    error::codes::*,
    network::TESTNET,
    resources::{Adjustment::*, ResourceChange::*, *},
    wire,
    xdr::*,
};
use support::{Rpc, batch};
fn data() -> SorobanTransactionData {
    SorobanTransactionData {
        resource_fee: 29390,
        resources: SorobanResources {
            instructions: 10001,
            disk_read_bytes: 1025,
            write_bytes: 1616,
            ..Default::default()
        },
        ..Default::default()
    }
}
fn settings() -> NetworkResourceSettings {
    NetworkResourceSettings {
        network_passphrase: TESTNET.into(),
        protocol_version: 27,
        latest_ledger: 102,
        limits: ResourceLimits {
            instructions: 100_000_000,
            disk_read_bytes: 100_000,
            write_bytes: 100_000,
            memory_bytes: 40_000_000,
            footprint_entries: 100,
        },
        fees: FeeRates {
            per_instruction_increment: 100,
            per_disk_read_kb: 10,
            per_write_kb: 1000,
        },
    }
}
mod network_settings;
mod policy;
mod price;
