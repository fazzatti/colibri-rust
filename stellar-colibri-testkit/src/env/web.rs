use super::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

fn text<T: ToString>(e: T) -> String {
    e.to_string()
}

/// Wasm-compatible interface for TypeScript. Calls use the same engine as [StellarEnv].
/// JSON preserves wire field names and XDR payloads. Errors become JavaScript exceptions.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub struct WebEnv(StellarEnv);

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
impl WebEnv {
    /// Construct from [EnvConfig] JSON. Pass "{}" to use standalone defaults.
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen(constructor))]
    pub fn new(config: &str) -> Result<WebEnv, String> {
        let cfg = serde_json::from_str(config).map_err(text)?;
        StellarEnv::with_config(cfg).map(WebEnv).map_err(text)
    }
    /// Route one HTTP request locally. Supply the method, absolute URL and raw body.
    /// Returns JSON containing the HTTP status and response body. Never makes a network call.
    pub fn http(&self, method: &str, url: &str, body: &[u8]) -> Result<String, String> {
        let url = url::Url::parse(url).map_err(text)?;
        let (status, value) = self.0.route(method, &url, body);
        Ok(json!({"status":status,"body":value}).to_string())
    }
    /// Submit a JSON-RPC request string. Returns the corresponding JSON-RPC response string.
    pub fn request(&self, json: &str) -> Result<String, String> {
        self.0
            .json_rpc(serde_json::from_str(json).map_err(text)?)
            .map(text)
            .map_err(text)
    }
    /// Execute a signed base64 XDR envelope, closing a ledger, and return the confirmed RPC row.
    pub fn execute(&self, envelope: &str) -> Result<String, String> {
        let tx = decode(envelope).map_err(text)?;
        self.0
            .execute(tx)
            .and_then(|r| r.json())
            .map(text)
            .map_err(text)
    }
    /// Fund an existing public key once, returning the balance in stroops as a bigint.
    pub fn fund(&self, address: &str) -> Result<i64, String> {
        self.0
            .fund(&address.parse().map_err(text)?)
            .map(|a| a.balance)
            .map_err(text)
    }
    /// Create a fixture from a G address and starting balance in stroops.
    pub fn create_account(&self, address: &str, stroops: i64) -> Result<(), String> {
        self.0
            .create_account(&address.parse().map_err(text)?, stroops)
            .map(|_| ())
            .map_err(text)
    }
    /// Get the current balance in stroops or undefined for a missing account.
    pub fn balance(&self, address: &str) -> Result<Option<i64>, String> {
        Ok(self.0.balance(&address.parse().map_err(text)?))
    }
    /// Set the inclusion fee per operation in stroops.
    pub fn set_base_fee(&self, stroops: u32) {
        self.0.set_base_fee(stroops)
    }
    /// Return the active fee schedule as JSON.
    pub fn fees(&self) -> String {
        serde_json::to_string(&self.0.fees()).expect("fee schedule")
    }
    /// Replace the fee schedule with a JSON document in the format returned by [Self::fees].
    pub fn set_fees(&self, rates: &str) -> Result<(), String> {
        self.0
            .set_fees(&serde_json::from_str(rates).map_err(text)?)
            .map_err(text)
    }
    /// Return the effective network configuration as JSON.
    pub fn config(&self) -> String {
        serde_json::to_string(&self.0.config()).expect("network settings")
    }
    /// Return a complete live ledger entry as base64 XDR, or undefined for a missing entry.
    pub fn entry(&self, key: &str) -> Result<Option<String>, String> {
        Ok(self.0.entry(&decode(key).map_err(text)?).as_ref().map(b64))
    }
    /// Return a retained, expired persistent entry as base64 XDR for a base64 ledger key.
    pub fn archived_entry(&self, key: &str) -> Result<Option<String>, String> {
        Ok(self
            .0
            .archived_entry(&decode(key).map_err(text)?)
            .as_ref()
            .map(b64))
    }
    /// Seed archived base64 ledger-entry XDR at its previous last live ledger.
    pub fn put_archived_entry(&self, entry: &str, live_until: u32) -> Result<(), String> {
        self.0
            .put_archived_entry(decode(entry).map_err(text)?, live_until)
            .map_err(text)
    }
    /// Install a base64 ledger-entry fixture, including a live-until ledger for contract entries.
    pub fn put_entry(&self, entry: &str, live_until: Option<u32>) -> Result<(), String> {
        self.0
            .put_entry(decode(entry).map_err(text)?, live_until)
            .map_err(text)
    }
    /// Install two base64 XDR ledger entries, preserving the TTL modification sequence.
    /// Both must pass [StellarEnv::put_entry_with_ttl] validation before either is changed.
    pub fn put_entry_with_ttl(&self, entry: &str, ttl: &str) -> Result<(), String> {
        self.0
            .put_entry_with_ttl(decode(entry).map_err(text)?, decode(ttl).map_err(text)?)
            .map_err(text)
    }
    /// Return [Receipt::host_metrics] as JSON for a hex transaction hash.
    /// The result is absent for pending, unknown or evicted transactions.
    pub fn host_metrics(&self, hash: &str) -> Result<Option<String>, String> {
        let mut id = [0; 32];
        hex::decode_to_slice(hash, &mut id).map_err(text)?;
        Ok(self
            .0
            .receipt(&id)
            .map(|r| json!(r.host_metrics()).to_string()))
    }
    /// Return the current ledger header in base64 XDR.
    pub fn header(&self) -> String {
        b64(&self.0.header())
    }
    /// Get pending envelopes as a JSON array of base64 XDR strings.
    pub fn pending(&self) -> String {
        json!(self.0.pending().iter().map(b64).collect::<Vec<_>>()).to_string()
    }
    /// Return the JSON string of parameters from [StellarEnv::settings_request].
    pub fn settings_request() -> String {
        StellarEnv::settings_request().to_string()
    }
    /// Load all settings atomically from a base64 RPC result serialized as JSON.
    pub fn load_settings(&self, response: &str) -> Result<(), String> {
        self.0
            .load_settings(&serde_json::from_str(response).map_err(text)?)
            .map_err(text)
    }
    /// Override a network setting using base64 ConfigSettingEntry XDR.
    pub fn configure(&self, setting: &str) -> Result<(), String> {
        self.0
            .configure(decode(setting).map_err(text)?)
            .map_err(text)
    }
    /// Enable explicit ledger closure or switch back to automatic closure.
    pub fn manual(&self, enabled: bool) {
        self.0.set_mode(if enabled {
            CloseMode::Manual
        } else {
            CloseMode::Auto
        })
    }
    /// Advance the ledger timestamp by whole seconds and return the new timestamp as a bigint.
    pub fn advance_time(&self, seconds: u64) -> Result<u64, String> {
        self.0.advance_time(seconds).map_err(text)
    }
    /// Close the requested number of ledgers and return the final sequence.
    pub fn advance_ledgers(&self, count: u32) -> Result<u32, String> {
        self.0.advance_ledgers(count).map_err(text)
    }
    /// Close one ledger and return the confirmed rows as a JSON array string.
    pub fn close_ledger(&self) -> Result<String, String> {
        self.0
            .close_ledger()
            .and_then(|receipts| {
                receipts
                    .iter()
                    .map(Receipt::json)
                    .collect::<EnvResult<Vec<_>>>()
            })
            .map(|rows| Value::Array(rows).to_string())
            .map_err(text)
    }
    /// Fail the next RPC call before execution or, when true, after processing it.
    pub fn fail_next(&self, after: bool) {
        self.0.fail_next(if after {
            RpcFault::LostResponse
        } else {
            RpcFault::Unavailable
        })
    }
    /// Serialize a portable snapshot for file storage or subsequent restoration.
    pub fn snapshot(&self) -> String {
        self.0.snapshot().to_json()
    }
    /// Create a new environment from a Rust or TypeScript snapshot JSON string.
    pub fn restore(snapshot: &str) -> Result<WebEnv, String> {
        Ok(WebEnv(
            Snapshot::from_json(snapshot).map_err(text)?.restore(),
        ))
    }
    /// Fork this environment. Further mutations are independent.
    pub fn fork(&self) -> WebEnv {
        WebEnv(self.0.fork())
    }
}
