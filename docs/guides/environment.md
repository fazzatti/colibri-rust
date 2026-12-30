# Test applications on an in-memory ledger

Use this environment when you need to check what a client signed, which changes reached the ledger or how a backend recovers from a lost response. Each test can start with empty accounts, deploy the real contract once, then fork the deployment. The Rust package includes the Soroban host. Neither Docker nor access to a public network is required to run the tests.

## Add a test dependency

Enable `env` in your development dependencies with Rust 1.93 or newer. Existing Quickstart and recorder code continues to work. The default testkit build leaves out the simulator and Soroban host. The `stellar-colibri` runtime has no feature flags.

```toml
[dev-dependencies]
stellar-colibri = "1.1.0"
stellar-colibri-testkit = { version = "1.1.0", features = ["env"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Use disposable test keys only. Never pass production secrets to the in-memory environment. The protocol 30 Soroban host depends on `crypto-bigint 0.5.5`, which has a [timing advisory](https://rustsec.org/advisories/RUSTSEC-2026-0387.html). Use freshly generated keypairs even when replaying Mainnet settings. Keep original signing keys out of fixtures, snapshots and logs. For a transaction that requires a production signature, use your normal secure signing process outside this environment.

## Pay an account and check the ledger

The client requests account data, builds a time-bound transaction, signs, submits and polls it. The test reads balances directly from the same ledger. The fixed clock and public test seeds make the payment reproducible. Never use these keys outside test fixtures.

```rust
use stellar_colibri::{Asset, LocalSigner, TransactionConfig, TransactionFee,
    xdr::{Operation, OperationBody, PaymentOp}};
use stellar_colibri_testkit::env::{EnvConfig, Snapshot, StellarEnv};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::with_config(EnvConfig {
        timestamp: 1_700_000_000,
        ..EnvConfig::default()
    })?;
    let client = env.client();
    let sender = LocalSigner::from_seed([1; 32]);
    let recipient = LocalSigner::from_seed([2; 32]).public_key();
    client.fund(&sender.public_key()).await?;
    client.fund(&recipient).await?;
    let before = env.snapshot();
    let payment = Operation {
        source_account: None,
        body: OperationBody::Payment(PaymentOp {
            destination: recipient.clone().into(),
            asset: Asset::Native,
            amount: 10_000_000,
        }),
    };
    let tx = TransactionConfig::signed_by(&sender)
        .fee(TransactionFee::Base(100))
        .timeout(60)
        .operation(payment);
    let paid = client.classic(tx).await?;
    assert_eq!(paid.fee_charged, 100);
    assert_eq!(env.balance(&recipient), Some(100_010_000_000));
    assert_eq!(env.balance(&sender.public_key()), Some(99_989_999_900));

    let replay = Snapshot::from_json(&before.to_json())?.restore();
    assert_eq!(replay.balance(&recipient), Some(100_000_000_000));
    assert_eq!(replay.header().ledger_seq, 1);
    Ok(())
}
```

The recipient receives 1 XLM (10,000,000 stroops). The sender also pays 100 stroops for inclusion. The restored network is still at genesis. See [the payment lesson](../../examples/environment/payment.rs) to sign an XDR envelope and save a pending transaction to disk.

## Connect an existing backend

Colibri already exposes `Client` and `Client::new`. The environment adds `env.client()` for applications that accept a Colibri client. The injected RPC and HTTP transports stay in process. The placeholder endpoint on that client cannot be opened with a separate HTTP client. If the backend takes a network configuration or URL, keep the loopback server alive while it runs.

```rust
use stellar_colibri::Client;
use stellar_colibri_testkit::env::StellarEnv;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    let server = env.serve().await?;
    let backend = Client::new(server.network_config())?;
    assert_eq!(backend.rpc().latest_ledger().await?.sequence, 1);
    env.close_ledger()?;
    assert_eq!(backend.rpc().latest_ledger().await?.sequence, 2);
    server.shutdown().await;
    Ok(())
}
```

`serve()` asks the OS for an available port. `serve_on(port)` selects a port. Both bind to `127.0.0.1`. The configuration carries the standalone passphrase and HTTP endpoints. A regular HTTP client builds time bounds from its own system clock. Start near wall time or set matching explicit bounds after moving the virtual clock far ahead. The in-process client uses ledger time for its transaction builder and submission timeout.

| Interface | Supported calls |
| --- | --- |
| Direct Rust | `simulate`, `submit`, `execute`, `pending`, `receipt`, `entry`, `header` and the controls below |
| RPC in process or POST `/rpc` | `getHealth`, `getNetwork`, `getVersionInfo`, `getLatestLedger`, `getFeeStats`, `getLedgerEntries`, `simulateTransaction`, `sendTransaction`, `getTransaction`, `getTransactions`, `getLedgers`, `getEvents` |
| Friendbot | GET or POST `/friendbot?addr=G…` funds a missing account. Repeated calls leave its balance unchanged. |

Horizon is outside the environment. The local server returns 404 for Horizon routes. Use Stellar RPC for account entries, transaction status and history. A test that requires Horizon should use [Quickstart](quickstart.md).

Pass named parameters and base64 XDR. `rpc` returns a method result. `json_rpc` accepts a single JSON-RPC 2.0 request and returns the response envelope. `entry` returns a live, complete XDR `LedgerEntry`. RPC splits the entry data, extension, last modification ledger and optional live-until ledger. Use `create_account`, `fund` and `put_entry` for setup. These direct writes bypass transaction processing and do not produce transaction events. Supply a live-until sequence for contract code and data.

## Choose network settings

Use a preset when the application depends on transaction limits, resource prices or storage lifetimes. Presets contain the protocol 30 configuration entries. They start with empty application state on the standalone signing domain. The environment never connects to a public network on startup.

```rust
use stellar_colibri_testkit::env::{NetworkPreset, StellarEnv, xdr::{ConfigSettingEntry, ConfigSettingId}};

let env = StellarEnv::for_network(NetworkPreset::Mainnet);
let Some(ConfigSettingEntry::StateArchival(policy)) =
    env.setting(ConfigSettingId::StateArchival) else { panic!("Missing archival policy") };
assert_eq!(policy.min_persistent_ttl, 2_073_600);
assert_eq!(env.header().max_tx_set_size, 1_000);
```

| Preset | Settings source | Classic operations per ledger | Minimum temporary TTL | Minimum persistent TTL |
| --- | --- | ---: | ---: | ---: |
| `Quickstart` | Standalone Core 30.0.0 | 100 | 720 | 120,960 |
| `Testnet` | Ledger 6,512,468 | 200 | 720 | 120,960 |
| `Mainnet` | Ledger 66,258,900 | 1,000 | 17,280 | 2,073,600 |

All lifetimes are in ledgers. The maximum is 3,110,400. The presets include the cost tables, rent curve, state-size window, eviction cursor, resource and execution limits, frozen ledger keys and permitted transaction hashes. See [configuration provenance](../../NOTICE.md#compatibility-data). To set time or queue options as well, supply `preset: Some(NetworkPreset::Testnet)` in `EnvConfig`. Omitting `preset` in Rust or the low-level Wasm constructor retains the original fixed Testnet 6,508,333 cost tables.

The archive retains expired persistent entries locally. `entry` and `getLedgerEntries` stop returning them after their last live ledger. `archived_entry` inspects them without extending lifetime. Expired temporary entries are discarded. To test restoration without waiting, use `put_archived_entry(entry, last_live_ledger)` with persistent data or code whose last modification precedes or equals the last live ledger. That ledger must be earlier than the current sequence. Restoring a footprint or running a prepared invocation that requests restoration charges the selected policy's rent.

A preset does not copy live accounts, contracts or the network's historical archive. Seed the entries a test needs, including live-until ledgers for contract data. Existing contract IDs and signatures depend on the network passphrase. A deliberate replay of public data must use its original signing domain and ledger context. Keep signing keys and submissions local to test networks.

## Replay a contract entry with its TTL

A lifetime extension changes the TTL record independently of the contract value. If you only have the last live sequence, call `put_entry(entry, Some(last_live))`. To compare the exact metadata from a later extension, supply both original ledger entries. Read their `State` changes from a closed ledger or capture them locally before the transaction.

```rust
use stellar_colibri::ledger::keys;
use stellar_colibri_testkit::env::{EnvConfig, StellarEnv, xdr::*};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let local = StellarEnv::with_config(EnvConfig { sequence: 40, ..Default::default() })?;
    let data = LedgerEntry {
        last_modified_ledger_seq: 17,
        data: LedgerEntryData::ContractData(ContractDataEntry {
            contract: ScAddress::Contract(ContractId(Hash([7; 32]))),
            key: ScVal::U32(1),
            val: ScVal::I32(42),
            durability: ContractDataDurability::Persistent,
            ..Default::default()
        }),
        ..Default::default()
    };
    let key = data.to_key();
    let ttl = LedgerEntry {
        last_modified_ledger_seq: 32,
        data: LedgerEntryData::Ttl(TtlEntry {
            key_hash: keys::hash_ledger_key(&key)?,
            live_until_ledger_seq: 60,
        }),
        ..Default::default()
    };
    local.put_entry_with_ttl(data.clone(), ttl.clone())?;
    assert_eq!(local.entry(&ttl.to_key()), Some(ttl));
    local.advance_ledgers(21)?;
    assert_eq!(local.archived_entry(&key), Some(data));
    Ok(())
}
```

Use `putEntryWithTtl(entryXdr, ttlXdr)` in TypeScript. Both inputs are complete base64 `LedgerEntry` values. A mismatched key hash, an invalid entry, a modification after the current ledger or an expired TTL leaves the ledger unchanged. Check the source keys and the replay sequence before retrying. Use `put_archived_entry` for an already expired persistent value.

## Match current rent and resource usage

The sampled size of live state can change between closes. This changes storage prices even when the instructions and bytes are identical. Capture the settings from the same ledger window as the transaction, then save a snapshot for subsequent offline runs.

```no_run
use stellar_colibri::{Client, NetworkConfig};
use stellar_colibri_testkit::env::{NetworkPreset, StellarEnv};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rpc = Client::new(NetworkConfig::testnet())?;
    let local = StellarEnv::for_network(NetworkPreset::Testnet);
    let settings = rpc.rpc()
        .request("getLedgerEntries", StellarEnv::settings_request()).await?;
    local.load_settings(&settings)?;
    local.snapshot().save("testnet-settings.json")?;
    Ok(())
}
```

This optional call reads public configuration. `load_settings` expects the result object with base64 XDR for every stored setting. It verifies completeness and key identity, validates the new prices and limits, checks pending bids and commits the update atomically. It replaces Soroban overrides while preserving accounts, the clock, the signing domain, the classic header limits and the base fee. Reapply custom rates after importing. If an import fails, inspect the protocol version, active queue and response format before retrying.

`simulate` returns a resource request with a safety margin. After inclusion, call `receipt.host_metrics()` to inspect actual host usage such as `cpu_insn`, `mem_byte` and `ledger_write_byte`. For instance, `mem_byte` is memory charged to the contract by the host. It excludes the memory used by your test process. `receipt.result.fee_charged` is the settled total in stroops after any refund. A classic transaction has no host counters. Failed host invocations can have partial counters. Exact replay also requires the same envelope, footprint, ledger entries, lifetimes, ledger time, protocol, authorization and relevant randomness.

## Control time, queues and failures

The default network starts at ledger 1 using the standalone Quickstart passphrase, a five-second close interval, a 0.5 XLM base reserve, 10,000 XLM of Friendbot funding and a queue of 100. It retains 1,024 ledgers including the current closed ledger. Set `EnvConfig` before creating the environment to change these values, the genesis timestamp, passphrase or 32-byte randomness seed.

| Scenario | How to drive it |
| --- | --- |
| An ordinary client that waits for confirmation | Automatic mode replies `PENDING` and closes before returning. A subsequent lookup sees the outcome. |
| Check a pending transaction | Select `CloseMode::Manual`. Call `submit`, inspect `pending`, then call `close_ledger`. A polling client needs another task to close the ledger. |
| Apply one envelope now | `execute` admits it and closes a ledger. If the bid cannot fit, `EnvError::Deferred(hash)` leaves it pending. Check `Receipt::is_success()` before treating inclusion as success. |
| Exercise expiry | `advance_time(seconds)` changes the test clock only. `advance_ledgers(n)` closes n ledgers and adds the configured seconds on every close. TTL is measured in ledgers. |
| Run a background ticker | In Tokio, retain the guard from `interval(period)`. It selects manual mode. Each wall-clock tick closes one ledger. Dropping the guard stops ticking and leaves manual mode selected. |
| Rehearse a retry | `fail_next(RpcFault::Unavailable)` drops the next RPC before dispatch. `LostResponse` processes it and drops the reply. Query the original transaction hash before retrying. |

The queue admits one pending transaction per source. A sufficiently priced fee bump can replace it. `DUPLICATE` means the hash is already queued or retained. `TRY_AGAIN_LATER` signals congestion or a source conflict. `ERROR` includes an XDR rejection. A transaction that fails during application can consume its fee and sequence even though operation writes roll back. Check the result codes and operation metadata before rebuilding. A missing receipt can mean pending work or history that has aged out.

## Reproduce surge pricing

Use manual mode to let bids compete in a single close. `capacity` controls admission to the pending queue. Set it high enough to admit the traffic you want to compare. The per-ledger limits are independent.

```rust
use stellar_colibri_testkit::env::{CloseMode, EnvConfig, NetworkPreset, StellarEnv, SurgeLimits};

let env = StellarEnv::with_config(EnvConfig {
    preset: Some(NetworkPreset::Mainnet),
    mode: CloseMode::Manual,
    surge: SurgeLimits {
        classic_operations: Some(2),
        soroban_transactions: Some(3),
        ..Default::default()
    },
    ..Default::default()
})?;
assert_eq!(env.fees().base, 100);
# Ok::<(), stellar_colibri_testkit::env::EnvError>(())
```

[Run the fee auction](../../examples/environment/surge.rs) with single-operation bids of 200, 900 and 500 stroops. The ledger holds two operations. Both winning payments pay 500. The deferred payment keeps its balance and sequence until it clears for 100 in the next ledger.

- The classic phase ranks inclusion bids per operation. A fee bump adds an operation. `dex_operations` optionally limits exchange traffic. Smaller transactions can fill a remaining gap.
- Soroban bids exclude the declared resource fee. The scheduler checks transaction count, bandwidth, disk reads, writes and CPU. Overlapping writes or reads of a written key must respect dependency limits. A fee bump counts the signed inner envelope's bytes for resource pricing.
- The clearing price stays at the floor when everything fits. Under contention, inspect `Receipt::inclusion_rate` and `getFeeStats`. The final fee includes nonrefundable costs and actual rent or event costs. Unused refundable fees return to the payer.
- Identical bids keep their submission order for repeatable tests. Use the transaction hash for reconciliation because placement and execution order can differ across phases. A replacement fee bump must bid at least ten times the queued inclusion rate per operation.

## Branch, replay and price a deployment

```rust
use stellar_colibri_testkit::env::{EnvConfig, StellarEnv};

let initial = StellarEnv::with_config(EnvConfig {
    timestamp: 1_700_000_000,
    ..EnvConfig::default()
})?;
let branch = initial.fork();
let mut rates = branch.fees();
rates.base = 500;
rates.instructions *= 2;
branch.set_fees(&rates)?;
branch.advance_time(3_600)?;
branch.advance_ledgers(4)?;
assert_eq!(branch.header().scp_value.close_time.0, 1_700_003_620);
assert_eq!(initial.header().ledger_seq, 1);
assert_eq!(initial.fees().base, 100);
# Ok::<(), stellar_colibri_testkit::env::EnvError>(())
```

A cloned handle shares state. A fork shares immutable data until a write and then diverges. `snapshot()` captures the working header, configuration, live and archived entries, queue and retained history. `snapshot.restore()` creates a new environment each time. Listeners, timers and injected failures belong to the original process. Start them again if needed.

`snapshot.save(path)` creates a new file and refuses to overwrite an existing one. Load it with `Snapshot::load(path)?.restore()`. Rust and TypeScript share versioned JSON with base64 XDR and a checksum. Treat the file as sensitive test data because signed envelopes and contract values can be present. Use trusted fixtures and keep an original copy. An incompatible version, damaged checksum or inconsistent ledger requires a fresh export.

The initial inclusion floor is 100 stroops per operation. `set_base_fee` changes that floor. `set_fees` replaces the full schedule atomically, including instruction, entry, bandwidth, history and event rates. Use `configure` for an XDR `ConfigSettingEntry` such as rent or resource limits. Read the active rates first and re-simulate before signing when prices change. The effective settings and outstanding bids are part of every snapshot.

The [counter lesson](../../examples/environment/counter.rs) uploads Wasm, deploys it, previews a call without writing, and forks the deployment to run against two fee schedules. Soroban simulation and application use the Rust simulation library and host, including authorization, budgets, footprint checks, resource charges and storage lifetime. The simulator stores changes with the same XDR keys used by classic operations.

## Run the same ledger in TypeScript

Install the locally built package as described in the [TypeScript guide](../../stellar-colibri-testkit/typescript/README.md). The Node-compatible server loads the bundled Wasm. Its consumer does not need Deno or a custom HTTP handler.

```text
import { startStellarEnv } from "stellar-colibri-env/server"

const local = await startStellarEnv({ preset: "testnet" })
try {
  const { rpcUrl, networkPassphrase } = local.networkConfig
  console.log(rpcUrl, networkPassphrase)
  local.env.advanceLedgers(3)
} finally {
  await local.close()
}
```

Pass `createNetwork: NetworkConfig.CustomNet` to receive a Colibri TypeScript network object. Use `port` to request a fixed port or omit it for automatic allocation. [The Node lesson](../../examples/environment/server.mts) runs a client against the server and a restored snapshot. [The offline payment](../../examples/environment/payment.ts) signs an envelope and confirms only a fork. The portable module exposes `StellarEnv.create` and `StellarEnv.restore` without loading Node's HTTP library. Use `bigint` for balances and time deltas.

## Verify against Stellar

| Command from the repository root | What it checks |
| --- | --- |
| `make test-environment` | Existing SDK Quickstart cases through the simulator's loopback RPC |
| `make test-quickstart` | The same client suite against the pinned Docker ledger |
| `make test-env-networks` | Public network configuration, unsigned simulations and local replays of confirmed transactions |
| `make test-env-replay` | The public checks with a required confirmed Stellar Asset Contract replay on each network |

The public checks need read access to both RPC endpoints. They submit no transactions to public networks. The [comparison program](../../stellar-colibri-testkit/examples/compare-networks.rs) fails on governance drift and refreshes the state-size sample and eviction cursor. It compares the resource XDR, minimum fee, authorization and return values for a fresh counter upload, native asset reads and TTL extension. Confirmed payments or account creations are replayed from ledger metadata. The [host replay](../../stellar-colibri-testkit/examples/compare-networks/host.rs) selects successful built-in asset calls with reconstructible inputs in the current rent window. It submits every call charged to the same fee payer before closing the local ledger. All initial fees affect the balance seen by the first refund. Each result, debit, refund, fee breakdown, event, ledger change and deterministic Core counter must match. A group that depends on an unsupported call or unavailable starting state is ineligible. If no qualifying call is available, the ordinary run prints a skip. The strict command fails in that case. Retry after new ledgers close. A provider error or changed governance setting needs investigation before accepting new reference data.

The simulator implements classic account, payment, trustline, offer, path payment, liquidity pool, sponsorship, claimable balance and clawback operations. Inflation is disabled and V0 envelopes are rejected. The environment models admission, scheduling, ledger closes and archival locally. It has no peer consensus, transaction gossip, bucket-list scanner or Horizon service. A live network's relay drops, tie-breaking, metadata order, wall-clock invocation timing, ledger hashes and random seeds can differ. Use [Quickstart](quickstart.md) for tests that rely on those behaviors.

## Reference and examples

[`stellar_colibri_testkit::env`](../reference/testkit/env.md) · [In-memory lessons](../../examples/environment/README.md) · [RPC transport](transport.md) · [Fees](fees.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
