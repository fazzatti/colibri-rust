# stellar_colibri_testkit::env

[API reference](../README.md) · [Test applications on an in-memory ledger](../../guides/environment.md)

In-memory Stellar ledger for testing client applications, transaction submission and Soroban execution.

## Walkthroughs

- [Create accounts and inspect ledger entries](../../guides/environment-accounts.md)
- [Advance time, close ledgers and run a timer](../../guides/environment-time.md)
- [Fork a ledger and isolate test cases](../../guides/environment-forks.md)
- [Save and replay a checkpoint](../../guides/environment-snapshots.md)
- [Admit, queue and confirm a transaction](../../guides/environment-submission.md)
- [Test classic operations and rollback](../../guides/environment-classic.md)
- [Choose a preset or import network settings](../../guides/environment-networks.md)
- [Set prices and reproduce a surge](../../guides/environment-fees.md)
- [Simulate and measure a contract call](../../guides/environment-contracts.md)
- [Expire, extend and restore contract storage](../../guides/environment-archive.md)
- [Connect a backend through RPC or Wasm](../../guides/environment-rpc.md)
- [Recover a submission after a lost response](../../guides/environment-recovery.md)
- [Page through receipts, ledgers and events](../../guides/environment-history.md)
- [Compare a replay with Stellar Core](../../guides/environment-parity.md)

## On this page

**Type alias** [`EnvResult`](#type-alias-envresult)

**Struct** [`EnvConfig`](#struct-envconfig) · [`FeeSchedule`](#struct-feeschedule) · [`LedgerTimer`](#struct-ledgertimer) · [`Receipt`](#struct-receipt) · [`Server`](#struct-server) · [`Snapshot`](#struct-snapshot) · [`StellarEnv`](#struct-stellarenv) · [`SurgeLimits`](#struct-surgelimits) · [`WebEnv`](#struct-webenv)

**Enum** [`Admission`](#enum-admission) · [`CloseMode`](#enum-closemode) · [`EnvError`](#enum-enverror) · [`NetworkPreset`](#enum-networkpreset) · [`RpcFault`](#enum-rpcfault)

**Import** [`xdr`](#import-xdr)

## Enum Admission

Submission result before ledger application. Use the returned hash for polling.

`pub enum Admission` · [Source](../../../stellar-colibri-testkit/src/env/tx.rs#L12)

| Variant and payload | Behavior |
| --- | --- |
| [`Pending([u8; 32])`](../../../stellar-colibri-testkit/src/env/tx.rs#L14) | Accepted, possibly already closed in automatic mode. |
| [`Duplicate([u8; 32])`](../../../stellar-colibri-testkit/src/env/tx.rs#L16) | This network already knows the hash. |
| [`TryAgainLater([u8; 32])`](../../../stellar-colibri-testkit/src/env/tx.rs#L18) | Queue full or another envelope from this source is pending. |
| [`Error([u8; 32], TransactionResult)`](../../../stellar-colibri-testkit/src/env/tx.rs#L20) | Rejected before inclusion. Contains the transaction hash and XDR reason. |

| Method | Behavior |
| --- | --- |
| [`pub fn hash(&self) -> [u8; 32]`](../../../stellar-colibri-testkit/src/env/tx.rs#L24) | Transaction hash in the configured signature domain. |

## Enum CloseMode

Close after each admission or wait for an explicit close or timer.

`pub enum CloseMode` · [Source](../../../stellar-colibri-testkit/src/env/mod.rs#L101)

[Default implementation](../../../stellar-colibri-testkit/src/env/mod.rs#L99) selects `CloseMode::Auto`.

| Variant and payload | Behavior |
| --- | --- |
| [`Auto`](../../../stellar-colibri-testkit/src/env/mod.rs#L104) | Close immediately, preserving the initial PENDING acknowledgement. |
| [`Manual`](../../../stellar-colibri-testkit/src/env/mod.rs#L106) | Hold accepted envelopes until a close. Drive time from another task when polling. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/env/mod.rs#L99) | Write the value through a Serde serializer. |

## Struct EnvConfig

Genesis settings for a standalone protocol 30 ledger. Monetary amounts use stroops. Pass this to `StellarEnv::with_config`. Set `timestamp` and `sequence` explicitly for replay. A preset loads network parameters without fetching accounts, changing the signature domain or opening an RPC connection. See [NetworkPreset] for the captured ledgers.

`pub struct EnvConfig` · [Source](../../../stellar-colibri-testkit/src/env/mod.rs#L130)

[Default implementation](../../../stellar-colibri-testkit/src/env/mod.rs#L171).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`preset: Option<NetworkPreset>`](../../../stellar-colibri-testkit/src/env/mod.rs#L133) | `None` | Network parameters to copy at genesis. None keeps the original Testnet 6,508,333 tables. |
| [`surge: SurgeLimits`](../../../stellar-colibri-testkit/src/env/mod.rs#L136) | `SurgeLimits::default()` | Per-ledger capacity overrides. Defaults to the network limits. |
| [`passphrase: String`](../../../stellar-colibri-testkit/src/env/mod.rs#L138) | `"Standalone Network ; February 2017"` | Signature domain. Defaults to Quickstart's standalone network. |
| [`timestamp: u64`](../../../stellar-colibri-testkit/src/env/mod.rs#L140) | `Current Unix time on native hosts or 1_800_000_000 in raw Wasm` | Unix seconds at genesis. Defaults to the native system clock or 1800000000 in raw Wasm. Set explicitly for replay. |
| [`sequence: u32`](../../../stellar-colibri-testkit/src/env/mod.rs#L142) | `1` | Initial closed ledger, between one and i32::MAX. |
| [`close_seconds: u32`](../../../stellar-colibri-testkit/src/env/mod.rs#L144) | `5` | Seconds added by each ordinary ledger close. Defaults to five. |
| [`base_fee: u32`](../../../stellar-colibri-testkit/src/env/mod.rs#L146) | `100` | Minimum inclusion fee per operation in stroops. Defaults to 100. |
| [`base_reserve: u32`](../../../stellar-colibri-testkit/src/env/mod.rs#L148) | `5_000_000` | Reserve per subentry in stroops. Defaults to 0.5 XLM. |
| [`funding: i64`](../../../stellar-colibri-testkit/src/env/mod.rs#L150) | `100_000_000_000` | Starting balance for Friendbot in stroops. Defaults to 10,000 XLM. |
| [`capacity: u32`](../../../stellar-colibri-testkit/src/env/mod.rs#L152) | `100` | Maximum pending envelopes, 1 through 4095 so fee events fit the operation index. Defaults to 100. |
| [`history: u32`](../../../stellar-colibri-testkit/src/env/mod.rs#L155) | `1024` | Closed ledgers retained for transaction, event and ledger queries, including the latest. Defaults to 1,024. Must be positive. Older receipts disappear without reversing their effects. |
| [`mode: CloseMode`](../../../stellar-colibri-testkit/src/env/mod.rs#L157) | `CloseMode::Auto` | Defaults to `CloseMode::Auto`. Select `CloseMode::Manual` to inspect the queue. |
| [`seed: [u8; 32]`](../../../stellar-colibri-testkit/src/env/mod.rs#L159) | `[0; 32]` | Input to deterministic host randomness. Defaults to 32 zero bytes. Independent of account keys. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/env/mod.rs#L128) | Write the value through a Serde serializer. |

## Enum EnvError

Local environment errors. A failed *included* transaction has a receipt instead.

`pub enum EnvError` · [Source](../../../stellar-colibri-testkit/src/env/mod.rs#L41)

| Variant and payload | Behavior |
| --- | --- |
| [`Invalid(String)`](../../../stellar-colibri-testkit/src/env/mod.rs#L44) | Invalid configuration, RPC parameters, fixture or snapshot. |
| [`Xdr(Error)`](../../../stellar-colibri-testkit/src/env/mod.rs#L47) | XDR input could not be decoded within the configured limits. |
| [`Json(Error)`](../../../stellar-colibri-testkit/src/env/mod.rs#L50) | A JSON document could not be decoded. |
| [`Io(Error)`](../../../stellar-colibri-testkit/src/env/mod.rs#L53) | Filesystem or loopback server failure. |
| [`Deferred([u8; 32])`](../../../stellar-colibri-testkit/src/env/mod.rs#L56) | The forced close filled before this transaction. Its hash remains pending for another ledger. |
| [`Rejected(Box<Admission>)`](../../../stellar-colibri-testkit/src/env/mod.rs#L59) | Submission refused before inclusion. See the RPC-compatible admission result. |

| Trait implementation | Behavior |
| --- | --- |
| `Display` · [`fn fmt(&self, f: &mut Formatter<'_>) -> Result`](../../../stellar-colibri-testkit/src/env/mod.rs#L40) | Format the value with the standard Rust display formatter. |

**Conversions and other implementations**

- [`impl Error for EnvError`](../../../stellar-colibri-testkit/src/env/mod.rs#L40)
- [`impl From<Error> for EnvError`](../../../stellar-colibri-testkit/src/env/mod.rs#L47)
- [`impl From<Error> for EnvError`](../../../stellar-colibri-testkit/src/env/mod.rs#L50)
- [`impl From<Error> for EnvError`](../../../stellar-colibri-testkit/src/env/mod.rs#L53)

## Type alias EnvResult

Result of a local operation. RPC application errors remain in the method response.

`pub type EnvResult<T> = Result<T, EnvError>;` · [Source](../../../stellar-colibri-testkit/src/env/mod.rs#L63)

## Struct FeeSchedule

Rates in stroops used by the protocol fee functions. Obtain the current rates with `StellarEnv::fees`, change selected fields and apply using `StellarEnv::set_fees`. For rent and resource limits, use `StellarEnv::configure` with an XDR setting.

`pub struct FeeSchedule` · [Source](../../../stellar-colibri-testkit/src/env/fees.rs#L8)

| Public field | Behavior |
| --- | --- |
| [`base: u32`](../../../stellar-colibri-testkit/src/env/fees.rs#L10) | Minimum inclusion bid per operation. |
| [`instructions: i64`](../../../stellar-colibri-testkit/src/env/fees.rs#L12) | Cost per 10,000 CPU instructions. |
| [`read_entry: i64`](../../../stellar-colibri-testkit/src/env/fees.rs#L14) | Flat fee per entry loaded from disk. |
| [`write_entry: i64`](../../../stellar-colibri-testkit/src/env/fees.rs#L16) | Flat fee per ledger entry written. |
| [`read_kib: i64`](../../../stellar-colibri-testkit/src/env/fees.rs#L18) | Fee per KiB of disk reads. |
| [`write_kib: i64`](../../../stellar-colibri-testkit/src/env/fees.rs#L20) | Fee per KiB written. |
| [`history_kib: i64`](../../../stellar-colibri-testkit/src/env/fees.rs#L22) | Fee per KiB in transaction history. |
| [`events_kib: i64`](../../../stellar-colibri-testkit/src/env/fees.rs#L24) | Fee per KiB of contract events and return value. |
| [`bandwidth_kib: i64`](../../../stellar-colibri-testkit/src/env/fees.rs#L26) | Fee per KiB of transaction bandwidth. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/env/fees.rs#L6) | Write the value through a Serde serializer. |

## Struct LedgerTimer

Wall-clock ledger driver. Dropping it leaves the environment in manual mode.

`pub struct LedgerTimer(/* private fields */);` · [Source](../../../stellar-colibri-testkit/src/env/native.rs#L157)

**Conversions and other implementations**

- [`impl Drop for LedgerTimer`](../../../stellar-colibri-testkit/src/env/native.rs#L158)

## Enum NetworkPreset

Offline protocol 30 settings. These select ledger parameters, never remote URLs or signing keys. Each preset starts with empty accounts and storage. The standalone passphrase is unchanged.

`pub enum NetworkPreset` · [Source](../../../stellar-colibri-testkit/src/env/profiles.rs#L7)

| Variant and payload | Behavior |
| --- | --- |
| [`Quickstart`](../../../stellar-colibri-testkit/src/env/profiles.rs#L9) | The standalone protocol 30 Quickstart used by this workspace. |
| [`Testnet`](../../../stellar-colibri-testkit/src/env/profiles.rs#L11) | Stellar Testnet at ledger 6,512,468. |
| [`Mainnet`](../../../stellar-colibri-testkit/src/env/profiles.rs#L13) | Stellar public network at ledger 66,258,900. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/env/profiles.rs#L5) | Write the value through a Serde serializer. |

## Struct Receipt

Confirmed ledger outcome, including failed applications.

`pub struct Receipt` · [Source](../../../stellar-colibri-testkit/src/env/tx.rs#L49)

| Public field | Behavior |
| --- | --- |
| [`hash: [u8; 32]`](../../../stellar-colibri-testkit/src/env/tx.rs#L51) | Network transaction hash. For a fee bump this identifies the outer envelope. |
| [`envelope: TransactionEnvelope`](../../../stellar-colibri-testkit/src/env/tx.rs#L53) | Signed XDR envelope. |
| [`ledger: u32`](../../../stellar-colibri-testkit/src/env/tx.rs#L55) | Sequence at inclusion. |
| [`created_at: u64`](../../../stellar-colibri-testkit/src/env/tx.rs#L57) | Close timestamp in Unix seconds. |
| [`index: u32`](../../../stellar-colibri-testkit/src/env/tx.rs#L59) | One-based application order in the ledger. |
| [`inclusion_rate: i64`](../../../stellar-colibri-testkit/src/env/tx.rs#L61) | Clearing price in stroops per operation, excluding resource fees. |
| [`placement: (usize, usize)`](../../../stellar-colibri-testkit/src/env/tx.rs#L63) | Zero-based stage and dependency group for Soroban. Classic receipts use (0, 0). |
| [`result: TransactionResult`](../../../stellar-colibri-testkit/src/env/tx.rs#L65) | Charged fee in stroops and protocol result codes. |
| [`meta: TransactionMeta`](../../../stellar-colibri-testkit/src/env/tx.rs#L67) | Protocol 30 metadata including operation changes, events and return value. |
| [`fee_changes: LedgerEntryChanges`](../../../stellar-colibri-testkit/src/env/tx.rs#L69) | Initial debit from the fee source. |
| [`refund_changes: LedgerEntryChanges`](../../../stellar-colibri-testkit/src/env/tx.rs#L71) | Unused refundable resource fee returned after application. |

| Method | Behavior |
| --- | --- |
| [`pub fn host_metrics(&self) -> BTreeMap<String, u64>`](../../../stellar-colibri-testkit/src/env/history.rs#L27) | Return deterministic Core counters for an included host invocation. For example, `cpu_insn` and `mem_byte` measure actual instructions and memory bytes. The transaction's requested resources include a safety margin and may be larger. Failed invocations can report partial usage. Classic operations, TTL maintenance and receipts without counters return an empty map. |
| [`pub fn is_success(&self) -> bool`](../../../stellar-colibri-testkit/src/env/tx.rs#L75) | True only for a successful transaction or successful inner fee-bump transaction. |

## Enum RpcFault

Inject a single RPC failure. Direct ledger controls remain available.

`pub enum RpcFault` · [Source](../../../stellar-colibri-testkit/src/env/mod.rs#L216)

| Variant and payload | Behavior |
| --- | --- |
| [`Unavailable`](../../../stellar-colibri-testkit/src/env/mod.rs#L218) | Drop the request before dispatch. |
| [`LostResponse`](../../../stellar-colibri-testkit/src/env/mod.rs#L220) | Process the method, then lose its response. Reconcile submissions by hash. |

## Struct Server

Loopback HTTP server guard. Dropping it cancels the listener and active connection tasks.

`pub struct Server` · [Source](../../../stellar-colibri-testkit/src/env/native.rs#L130)

| Method | Behavior |
| --- | --- |
| [`pub fn network_config(&self) -> NetworkConfig`](../../../stellar-colibri-testkit/src/env/native.rs#L137) | Pass this configuration to Colibri's Client::new. Includes RPC and Friendbot. The simulator does not provide Horizon. |
| [`pub fn rpc_url(&self) -> &str`](../../../stellar-colibri-testkit/src/env/native.rs#L141) | HTTP JSON-RPC URL for other clients or processes. |
| [`pub async fn shutdown(self)`](../../../stellar-colibri-testkit/src/env/native.rs#L145) | Stop serving and wait for the listener to exit. |

**Conversions and other implementations**

- [`impl Drop for Server`](../../../stellar-colibri-testkit/src/env/native.rs#L150)

## Struct Snapshot

Copy-on-write capture of the network, ledger entries, pending envelopes and retained history. Snapshots contain transaction contents. Treat files as trusted test fixtures.

`pub struct Snapshot(/* private fields */);` · [Source](../../../stellar-colibri-testkit/src/env/snapshot.rs#L209)

| Method | Behavior |
| --- | --- |
| [`pub fn restore(&self) -> StellarEnv`](../../../stellar-colibri-testkit/src/env/snapshot.rs#L219) | Create an independent environment. Multiple restores do not share writes. The saved close mode and queue are preserved. For manual mode schedule a closer before waiting for confirmations. Recreate listeners and client handles separately. |
| [`pub fn to_json(&self) -> String`](../../../stellar-colibri-testkit/src/env/snapshot.rs#L223) | Serialize a versioned UTF-8 document. Ledger data uses base64 XDR to preserve integer precision. |
| [`pub fn from_json(json: &str) -> EnvResult<Self>`](../../../stellar-colibri-testkit/src/env/snapshot.rs#L251) | Read a version 1 snapshot. Reject corrupt, incompatible or invalid ledger data. The checksum detects accidental changes. Only read fixtures from a trusted source. |
| [`pub fn save(&self, path: impl AsRef<Path>) -> EnvResult<()>`](../../../stellar-colibri-testkit/src/env/snapshot.rs#L264) | Create a UTF-8 JSON snapshot file. The parent directory must exist. An existing file or a failed write returns an I/O error. The writer never overwrites a previous snapshot. Choose a fresh path for a retry. Contains signed transaction data. |
| [`pub fn load(path: impl AsRef<Path>) -> EnvResult<Self>`](../../../stellar-colibri-testkit/src/env/snapshot.rs#L272) | Read a local UTF-8 snapshot file with the same checks as `Self::from_json`. |

## Struct StellarEnv

In-memory network handle. Clones share state. Use `Self::fork` for isolation.

`pub struct StellarEnv(/* private fields */);` · [Source](../../../stellar-colibri-testkit/src/env/mod.rs#L225)

[Default implementation](../../../stellar-colibri-testkit/src/env/mod.rs#L226) selects `StellarEnv::new()`.

| Method | Behavior |
| --- | --- |
| [`pub fn fees(&self) -> FeeSchedule`](../../../stellar-colibri-testkit/src/env/fees.rs#L30) | Read the active fee schedule. The protocol functions handle rounding and refunds. |
| [`pub fn set_fees(&self, rates: &FeeSchedule) -> EnvResult<()>`](../../../stellar-colibri-testkit/src/env/fees.rs#L59) | Atomically update the inclusion price and Soroban rates, retaining all resource limits. Start with `Self::fees` to preserve unrelated prices. Invalid schedules leave the previous configuration intact. Simulate again before signing under the new rates. |
| [`pub fn new() -> Self`](../../../stellar-colibri-testkit/src/env/mod.rs#L234) | Start at ledger 1 with no application accounts or contracts. Uses `EnvConfig::default`. Use `Self::for_network` to choose an explicit profile or `Self::with_config` to fix the clock. |
| [`pub fn with_config(config: EnvConfig) -> EnvResult<Self>`](../../../stellar-colibri-testkit/src/env/mod.rs#L241) | Validate the genesis policy and create a fresh ledger. Returns `EnvError::Invalid` for a blank passphrase, invalid sequence, zero close interval or history, invalid queue or surge limits, or funding below twice the base reserve. |
| [`pub fn config(&self) -> EnvConfig`](../../../stellar-colibri-testkit/src/env/mod.rs#L254) | Copy the running policy. `timestamp` and `sequence` retain their genesis values. Read `Self::header` for the current clock and height. Editing this copy has no effect. |
| [`pub fn header(&self) -> LedgerHeader`](../../../stellar-colibri-testkit/src/env/mod.rs#L259) | Copy the working XDR header including sequence, close time, reserves and fees. After `Self::advance_time`, `getLatestLedger` still describes the previous close until the next one. |
| [`pub fn set_mode(&self, mode: CloseMode)`](../../../stellar-colibri-testkit/src/env/mod.rs#L263) | Switch scheduling without flushing the pending queue. |
| [`pub fn set_base_fee(&self, fee: u32)`](../../../stellar-colibri-testkit/src/env/mod.rs#L267) | Change the per-operation inclusion floor in stroops for subsequent admissions and closes. |
| [`pub fn configure(&self, setting: ConfigSettingEntry) -> EnvResult<()>`](../../../stellar-colibri-testkit/src/env/mod.rs#L273) | Set a protocol cost or limit entry. Invalid fee or TTL settings leave the ledger intact. |
| [`pub fn create_account(&self, id: &AccountId, balance: i64) -> EnvResult<AccountEntry>`](../../../stellar-colibri-testkit/src/env/mod.rs#L279) | Create a fixture account with an XLM balance in stroops and return its stored XDR. Requires an absent account and at least twice the current base reserve. The initial sequence is the current ledger number shifted left 32 bits. No fee or event is produced. |
| [`pub fn fund(&self, id: &AccountId) -> EnvResult<AccountEntry>`](../../../stellar-colibri-testkit/src/env/mod.rs#L283) | Fund an absent account at the configured starting balance. Existing balances are unchanged. |
| [`pub fn balance(&self, id: &AccountId) -> Option<i64>`](../../../stellar-colibri-testkit/src/env/mod.rs#L293) | Current XLM balance in stroops. A missing account returns None. |
| [`pub fn entry(&self, key: &LedgerKey) -> Option<LedgerEntry>`](../../../stellar-colibri-testkit/src/env/mod.rs#L297) | Look up a live XDR entry with its last modification sequence and sponsorship extension. |
| [`pub fn archived_entry(&self, key: &LedgerKey) -> Option<LedgerEntry>`](../../../stellar-colibri-testkit/src/env/mod.rs#L303) | Read the retained value of expired persistent data or contract code. Live, missing and discarded temporary keys return None. This inspection neither makes the entry live nor charges rent. |
| [`pub fn put_archived_entry(&self, entry: LedgerEntry, live_until: u32) -> EnvResult<()>`](../../../stellar-colibri-testkit/src/env/mod.rs#L316) | Seed the archive without closing ledgers. The entry must be persistent contract data or code. Its last live ledger must precede the current sequence and cannot predate its last modification. Reject duplicate keys. Use a restore operation or a host invocation to bring the value back. |
| [`pub fn put_entry(&self, entry: LedgerEntry, live_until: Option<u32>) -> EnvResult<()>`](../../../stellar-colibri-testkit/src/env/mod.rs#L344) | Insert or replace a fixture without executing a transaction. Pass `None` for classic entries. For contract data or code, supply the inclusive last live sequence, at least the current ledger. Supply a complete [LedgerEntry] with a valid modification sequence. Invalid combinations fail before insertion. Use `Self::put_entry_with_ttl` for a captured TTL record, `Self::put_archived_entry` for expired state and `Self::configure` for protocol settings. |
| [`pub fn put_entry_with_ttl(&self, entry: LedgerEntry, ttl: LedgerEntry) -> EnvResult<()>`](../../../stellar-colibri-testkit/src/env/mod.rs#L352) | Install a contract data or code entry with the complete matching TTL entry. Use this for replay when the TTL has its own modification sequence or extension. Both arguments are ledger entries, as recorded by `LedgerEntryChange::State`. Replaces both values atomically. Invalid entries, a mismatched key hash, future modifications and expired lifetimes leave the ledger unchanged. |
| [`pub fn advance_time(&self, seconds: u64) -> EnvResult<u64>`](../../../stellar-colibri-testkit/src/env/mod.rs#L379) | Add a delta in seconds and return the new Unix timestamp. Does not close a ledger, run pending work or age storage. Overflow returns `EnvError::Invalid` and leaves the clock unchanged. Use `Self::advance_ledgers` for a deadline expressed in ledger numbers. |
| [`pub fn close_ledger(&self) -> EnvResult<Vec<Receipt>>`](../../../stellar-colibri-testkit/src/env/mod.rs#L384) | Close one ledger and return receipts in application order. Bids that did not fit remain pending without a fee debit or sequence change. |
| [`pub fn advance_ledgers(&self, count: u32) -> EnvResult<u32>`](../../../stellar-colibri-testkit/src/env/mod.rs#L393) | Close `count` consecutive ledgers and return the final sequence. Zero leaves state unchanged. Each close considers pending work, updates storage lifetimes and adds `EnvConfig::close_seconds`. Rejects sequence or timestamp overflow before the first close. For each close's receipts, call `Self::close_ledger` in a loop. |
| [`pub fn pending(&self) -> Vec<TransactionEnvelope>`](../../../stellar-colibri-testkit/src/env/mod.rs#L402) | Inspect queued envelopes in admission order. |
| [`pub fn simulate(&self, envelope: &TransactionEnvelope) -> EnvResult<Value>`](../../../stellar-colibri-testkit/src/env/mod.rs#L409) | Preview a single Soroban operation without committing it. The envelope must have no memo. Invalid inputs can return an error. Inspect the successful RPC result for an `error` field before decoding `transactionData`. Requested resources include safety margins. Use `Receipt::host_metrics` for actual execution counters. |
| [`pub fn submit(&self, envelope: TransactionEnvelope) -> EnvResult<Admission>`](../../../stellar-colibri-testkit/src/env/mod.rs#L417) | Validate a signed envelope and return its [Admission]. Inspect that value even on `Ok`. In automatic mode a new admission closes the ledger before returning `Admission::Pending`. In manual mode call `Self::close_ledger` and look up the hash with `Self::receipt`. Repeating a known hash returns `Admission::Duplicate` without enqueuing another copy. |
| [`pub fn execute(&self, envelope: TransactionEnvelope) -> EnvResult<Receipt>`](../../../stellar-colibri-testkit/src/env/mod.rs#L423) | Submit and force a close even in manual mode. Includes previously pending work. Returns `EnvError::Deferred` with the hash if congestion delays inclusion. Admission failures return an error. Inspect `Receipt::is_success` for execution failures. |
| [`pub fn receipt(&self, id: &[u8; 32]) -> Option<Receipt>`](../../../stellar-colibri-testkit/src/env/mod.rs#L429) | Copy the receipt for a confirmed transaction by its 32-byte network hash. A fee bump uses the outer hash. Missing, pending and no-longer-retained transactions all return `None`. A receipt can represent a failure. Check `Receipt::is_success`. |
| [`pub fn snapshot(&self) -> Snapshot`](../../../stellar-colibri-testkit/src/env/mod.rs#L433) | Take an immutable copy-on-write snapshot including queue and history. Excludes transport faults and timers. |
| [`pub fn fork(&self) -> Self`](../../../stellar-colibri-testkit/src/env/mod.rs#L450) | Start an isolated ledger from the current state, sharing immutable data until a write. This is equivalent to `self.snapshot().restore()`. Cloning a handle instead shares writes. Build new clients from the fork. Existing clients still point at the parent. |
| [`pub fn fail_next(&self, fault: RpcFault)`](../../../stellar-colibri-testkit/src/env/mod.rs#L456) | Replace any armed failure with a fault for the next RPC method on this shared ledger. Prepare the envelope before arming a submission failure. An intervening RPC read consumes it. Direct controls and inspection methods do not consume the fault. |
| [`pub fn client(&self) -> Client`](../../../stellar-colibri-testkit/src/env/native.rs#L65) | A normal Colibri client whose RPC and HTTP requests stay inside this environment. Its transaction builder observes ledger time. No listener or Docker process is needed. Pass the returned client directly to the application. Its placeholder URL cannot be used by an external HTTP client. Use `Self::serve` for a real loopback URL. |
| [`pub async fn serve(&self) -> EnvResult<Server>`](../../../stellar-colibri-testkit/src/env/native.rs#L91) | Listen on a system-assigned loopback port. Keep the returned guard alive. Requires a Tokio runtime with I/O enabled. The returned [Server] shares this ledger. A normal client built from `Server::network_config` uses its own system clock. |
| [`pub async fn serve_on(&self, port: u16) -> EnvResult<Server>`](../../../stellar-colibri-testkit/src/env/native.rs#L96) | Bind the HTTP endpoints to 127.0.0.1 on a specific port. Pass zero to ask the OS. Returns an I/O error if the port is unavailable. Requires a Tokio runtime with I/O. |
| [`pub fn interval(&self, period: Duration) -> EnvResult<LedgerTimer>`](../../../stellar-colibri-testkit/src/env/native.rs#L115) | Enter manual mode and close ledgers on a wall-clock interval. A zero duration is rejected. Each tick advances simulated time by `EnvConfig::close_seconds`. The first close follows the first real-time period. Dropping the guard stops the task and keeps manual mode. Restore `CloseMode::Auto` explicitly to close on the next admission. |
| [`pub fn for_network(preset: NetworkPreset) -> Self`](../../../stellar-colibri-testkit/src/env/profiles.rs#L96) | Start an empty local ledger with the preset's fees, limits, rent and archival policy. To customize the genesis time, queue or closing policy set `EnvConfig::preset` directly. |
| [`pub fn setting(&self, id: ConfigSettingId) -> Option<ConfigSettingEntry>`](../../../stellar-colibri-testkit/src/env/profiles.rs#L106) | Read an active XDR setting, including changes from `Self::configure`. Returns None if this setting is absent. |
| [`pub fn settings_request() -> Value`](../../../stellar-colibri-testkit/src/env/profiles.rs#L130) | Build the JSON parameters for a single read-only `getLedgerEntries` request for all protocol 30 configuration entries, including rent samples. This method performs no I/O. Pass the RPC result to `Self::load_settings`. |
| [`pub fn load_settings(&self, response: &Value) -> EnvResult<()>`](../../../stellar-colibri-testkit/src/env/profiles.rs#L140) | Atomically load a complete protocol 30 `getLedgerEntries` result in base64 format. Duplicate, missing, mismatched and invalid settings are rejected before any edits become visible. Existing contract and account data, the signing domain, the clock and header fields such as base fee do not change. This replaces any previous fee or Soroban lane overrides in the settings. Take a snapshot after loading to reuse the same moving rent window offline. |
| [`pub fn rpc(&self, method: &str, params: Value) -> EnvResult<Value>`](../../../stellar-colibri-testkit/src/env/rpc.rs#L168) | Call a named Stellar RPC method with JSON parameters. Returns its result without an envelope. Pass named parameters including base64 XDR where required. The returned value is the method result, including any simulation error or transaction status. Use `Self::json_rpc` for a JSON-RPC envelope with an ID and protocol error code. A lost response returns an I/O error after the normal state transition. |
| [`pub fn json_rpc(&self, request: Value) -> EnvResult<Value>`](../../../stellar-colibri-testkit/src/env/rpc.rs#L182) | Process a single JSON-RPC 2.0 request. Protocol errors are encoded in the response. An injected transport fault propagates separately. |

**Conversions and other implementations**

- [`impl RpcTransport for StellarEnv`](../../../stellar-colibri-testkit/src/env/native.rs#L30)
- [`impl Transport for StellarEnv`](../../../stellar-colibri-testkit/src/env/native.rs#L46)

## Struct SurgeLimits

Per-close overrides for testing surge pricing. An absent limit uses the selected network. Pending queue capacity is a separate admission limit. All explicit limits must be positive.

`pub struct SurgeLimits` · [Source](../../../stellar-colibri-testkit/src/env/profiles.rs#L38)

[Default implementation](../../../stellar-colibri-testkit/src/env/profiles.rs#L36).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`classic_operations: Option<u32>`](../../../stellar-colibri-testkit/src/env/profiles.rs#L41) | `None` | Classic operations per ledger, including the outer operation of a fee bump. |
| [`dex_operations: Option<u32>`](../../../stellar-colibri-testkit/src/env/profiles.rs#L44) | `None` | Optional additional ceiling on operations in transactions that use the DEX. |
| [`soroban_transactions: Option<u32>`](../../../stellar-colibri-testkit/src/env/profiles.rs#L47) | `None` | Soroban envelopes per ledger. Replaces the initial ContractExecutionLanes setting. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/env/profiles.rs#L36) | Write the value through a Serde serializer. |

## Struct WebEnv

Wasm-compatible interface for TypeScript. Calls use the same engine as [StellarEnv]. JSON preserves wire field names and XDR payloads. Errors become JavaScript exceptions.

`pub struct WebEnv(/* private fields */);` · [Source](../../../stellar-colibri-testkit/src/env/web.rs#L12)

| Method | Behavior |
| --- | --- |
| [`pub fn new(config: &str) -> Result<WebEnv, String>`](../../../stellar-colibri-testkit/src/env/web.rs#L18) | Construct from [EnvConfig] JSON. Pass "{}" to use standalone defaults. |
| [`pub fn http(&self, method: &str, url: &str, body: &[u8]) -> Result<String, String>`](../../../stellar-colibri-testkit/src/env/web.rs#L24) | Route one HTTP request locally. Supply the method, absolute URL and raw body. Returns JSON containing the HTTP status and response body. Never makes a network call. |
| [`pub fn request(&self, json: &str) -> Result<String, String>`](../../../stellar-colibri-testkit/src/env/web.rs#L30) | Submit a JSON-RPC request string. Returns the corresponding JSON-RPC response string. |
| [`pub fn execute(&self, envelope: &str) -> Result<String, String>`](../../../stellar-colibri-testkit/src/env/web.rs#L37) | Execute a signed base64 XDR envelope, closing a ledger, and return the confirmed RPC row. |
| [`pub fn fund(&self, address: &str) -> Result<i64, String>`](../../../stellar-colibri-testkit/src/env/web.rs#L46) | Fund an existing public key once, returning the balance in stroops as a bigint. |
| [`pub fn create_account(&self, address: &str, stroops: i64) -> Result<(), String>`](../../../stellar-colibri-testkit/src/env/web.rs#L53) | Create a fixture from a G address and starting balance in stroops. |
| [`pub fn balance(&self, address: &str) -> Result<Option<i64>, String>`](../../../stellar-colibri-testkit/src/env/web.rs#L60) | Get the current balance in stroops or undefined for a missing account. |
| [`pub fn set_base_fee(&self, stroops: u32)`](../../../stellar-colibri-testkit/src/env/web.rs#L64) | Set the inclusion fee per operation in stroops. |
| [`pub fn fees(&self) -> String`](../../../stellar-colibri-testkit/src/env/web.rs#L68) | Return the active fee schedule as JSON. |
| [`pub fn set_fees(&self, rates: &str) -> Result<(), String>`](../../../stellar-colibri-testkit/src/env/web.rs#L72) | Replace the fee schedule with a JSON document in the format returned by `Self::fees`. |
| [`pub fn config(&self) -> String`](../../../stellar-colibri-testkit/src/env/web.rs#L78) | Return the effective network configuration as JSON. |
| [`pub fn entry(&self, key: &str) -> Result<Option<String>, String>`](../../../stellar-colibri-testkit/src/env/web.rs#L82) | Return a complete live ledger entry as base64 XDR, or undefined for a missing entry. |
| [`pub fn archived_entry(&self, key: &str) -> Result<Option<String>, String>`](../../../stellar-colibri-testkit/src/env/web.rs#L86) | Return a retained, expired persistent entry as base64 XDR for a base64 ledger key. |
| [`pub fn put_archived_entry(&self, entry: &str, live_until: u32) -> Result<(), String>`](../../../stellar-colibri-testkit/src/env/web.rs#L94) | Seed archived base64 ledger-entry XDR at its previous last live ledger. |
| [`pub fn put_entry(&self, entry: &str, live_until: Option<u32>) -> Result<(), String>`](../../../stellar-colibri-testkit/src/env/web.rs#L100) | Install a base64 ledger-entry fixture, including a live-until ledger for contract entries. |
| [`pub fn put_entry_with_ttl(&self, entry: &str, ttl: &str) -> Result<(), String>`](../../../stellar-colibri-testkit/src/env/web.rs#L107) | Install two base64 XDR ledger entries, preserving the TTL modification sequence. Both must pass `StellarEnv::put_entry_with_ttl` validation before either is changed. |
| [`pub fn host_metrics(&self, hash: &str) -> Result<Option<String>, String>`](../../../stellar-colibri-testkit/src/env/web.rs#L114) | Return `Receipt::host_metrics` as JSON for a hex transaction hash. The result is absent for pending, unknown or evicted transactions. |
| [`pub fn header(&self) -> String`](../../../stellar-colibri-testkit/src/env/web.rs#L123) | Return the current ledger header in base64 XDR. |
| [`pub fn pending(&self) -> String`](../../../stellar-colibri-testkit/src/env/web.rs#L127) | Get pending envelopes as a JSON array of base64 XDR strings. |
| [`pub fn settings_request() -> String`](../../../stellar-colibri-testkit/src/env/web.rs#L131) | Return the JSON string of parameters from `StellarEnv::settings_request`. |
| [`pub fn load_settings(&self, response: &str) -> Result<(), String>`](../../../stellar-colibri-testkit/src/env/web.rs#L135) | Load all settings atomically from a base64 RPC result serialized as JSON. |
| [`pub fn configure(&self, setting: &str) -> Result<(), String>`](../../../stellar-colibri-testkit/src/env/web.rs#L141) | Override a network setting using base64 ConfigSettingEntry XDR. |
| [`pub fn manual(&self, enabled: bool)`](../../../stellar-colibri-testkit/src/env/web.rs#L147) | Enable explicit ledger closure or switch back to automatic closure. |
| [`pub fn advance_time(&self, seconds: u64) -> Result<u64, String>`](../../../stellar-colibri-testkit/src/env/web.rs#L155) | Advance the ledger timestamp by whole seconds and return the new timestamp as a bigint. |
| [`pub fn advance_ledgers(&self, count: u32) -> Result<u32, String>`](../../../stellar-colibri-testkit/src/env/web.rs#L159) | Close the requested number of ledgers and return the final sequence. |
| [`pub fn close_ledger(&self) -> Result<String, String>`](../../../stellar-colibri-testkit/src/env/web.rs#L163) | Close one ledger and return the confirmed rows as a JSON array string. |
| [`pub fn fail_next(&self, after: bool)`](../../../stellar-colibri-testkit/src/env/web.rs#L176) | Fail the next RPC call before execution or, when true, after processing it. |
| [`pub fn snapshot(&self) -> String`](../../../stellar-colibri-testkit/src/env/web.rs#L184) | Serialize a portable snapshot for file storage or subsequent restoration. |
| [`pub fn restore(snapshot: &str) -> Result<WebEnv, String>`](../../../stellar-colibri-testkit/src/env/web.rs#L188) | Create a new environment from a Rust or TypeScript snapshot JSON string. |
| [`pub fn fork(&self) -> WebEnv`](../../../stellar-colibri-testkit/src/env/web.rs#L194) | Fork this environment. Further mutations are independent. |

## Import xdr

The protocol types used in SDK signatures. Use this module to keep wire types compatible. Imported from `stellar_xdr`. [Import](../../../stellar-colibri-testkit/src/env/mod.rs#L14)
