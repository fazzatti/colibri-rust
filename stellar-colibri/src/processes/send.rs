use super::*;
use crate::{Client, ErrorCode, wire};
use serde_json::Value;
use std::time::Duration;
use tokio::time::{Instant, sleep};

/// Confirmation deadline and delay between RPC polls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SendOptions {
    /// Fallback timeout, 45 seconds by default.
    pub timeout: Duration,
    /// Delay between lookups, 500 milliseconds by default.
    pub wait_interval: Duration,
    /// Use the transaction’s remaining time window when available. Enabled by default.
    pub use_transaction_timeout: bool,
}
impl Default for SendOptions {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(45),
            wait_interval: Duration::from_millis(500),
            use_transaction_timeout: true,
        }
    }
}
impl SendOptions {
    /// Require a timeout of at least one second and a polling delay of at least 100
    /// milliseconds.
    pub fn validate(&self) -> Result<()> {
        if self.timeout < Duration::from_secs(1) {
            return Err(STX_003.failure());
        }
        if self.wait_interval < Duration::from_millis(100) {
            return Err(STX_004.failure());
        }
        Ok(())
    }
    fn effective_timeout(&self, tx: &TransactionEnvelope, now: u64) -> Duration {
        if self.use_transaction_timeout
            && let Some(seconds) = tx::timeout_seconds(tx, now)
        {
            return Duration::from_secs(seconds.try_into().unwrap_or(0));
        }
        self.timeout
    }
}
/// Outcome of a transaction lookup by hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransactionStatus {
    /// RPC has no result yet. The raw reply is available for diagnosis.
    NotFound(Value),
    /// Confirmed transaction with a successfully decoded receipt.
    Success(Box<Submission>),
    /// Failed transaction with its original failure response.
    Failed(Value),
}
/// Both rejected submissions and failed transactions retain their full RPC
/// evidence. Corrupt optional diagnostics never hide the original failure.
#[derive(Debug, Clone, thiserror::Error)]
#[error("Transaction {hash} failed")]
pub struct FailedSubmission {
    /// Submitted bytes are available through the native error, separate from serialized diagnostics.
    pub envelope: TransactionEnvelope,
    /// Locally computed transaction hash for reconciliation.
    pub hash: String,
    /// Decoded transaction, operation, resource and fee failures when available.
    pub failure: tx::TransactionFailure,
    /// Complete server response.
    pub response: Value,
    /// Decodable diagnostic events supplied with the failure.
    pub diagnostic_events: Vec<DiagnosticEvent>,
    /// Decoded transaction result if present and valid.
    pub result: Option<TransactionResult>,
    /// Decoded transaction metadata if present and valid.
    pub result_meta: Option<TransactionMeta>,
}
impl FailedSubmission {
    /// Borrow a rejected or failed submission carried as a native error cause.
    pub fn from_error(error: &ColibriError) -> Option<&Self> {
        use std::error::Error;
        error.source()?.downcast_ref()
    }
    fn into_error(self, code: ErrorCode) -> ColibriError {
        let data = json!({"txHash":self.hash,"failure":self.failure,"response":self.response,
            "errorResult":tx::parse_error_result(self.result.as_ref()),
            "resultXDR":self.response.get("errorResultXdr").or_else(||self.response.get("resultXdr")),
            "diagnosticEvents":self.response["diagnosticEventsXdr"]});
        code.data(data).with_cause(self)
    }
}
fn optional<T: ReadXdr>(value: &Value) -> Option<T> {
    value.as_str().and_then(|s| wire::from_base64(s).ok())
}
fn failure(code: ErrorCode, tx: &TransactionEnvelope, hash: &str, response: Value) -> ColibriError {
    let result = optional(&response["errorResultXdr"]).or_else(|| optional(&response["resultXdr"]));
    let result_meta = optional(&response["resultMetaXdr"]);
    let diagnostic_events = response["diagnosticEventsXdr"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(optional)
        .collect::<Vec<_>>();
    let failure = tx::parse_transaction_failure(
        tx,
        result.as_ref(),
        result_meta.as_ref(),
        &diagnostic_events,
    );
    FailedSubmission {
        envelope: tx.clone(),
        hash: hash.into(),
        result,
        result_meta,
        diagnostic_events,
        failure,
        response,
    }
    .into_error(code)
}
fn status_error(code: ErrorCode, hash: &str, response: Value) -> ColibriError {
    code.data(json!({"txHash":hash,"status":response["status"],"response":response}))
}
impl RpcClient {
    /// Look up a hash exactly once. This never resubmits a transaction.
    pub async fn get_transaction(&self, hash: &str) -> Result<TransactionStatus> {
        let raw = self
            .request("getTransaction", json!({"hash":hash}))
            .await
            .map_err(|e| STX_009.caused_by(e).with_data(json!({"txHash":hash})))?;
        match raw["status"].as_str() {
            Some("NOT_FOUND") => Ok(TransactionStatus::NotFound(raw)),
            Some("FAILED") => Ok(TransactionStatus::Failed(raw)),
            Some("SUCCESS") => Submission::from_rpc(hash, raw)
                .map(Box::new)
                .map(TransactionStatus::Success)
                .map_err(|e| STX_009.caused_by(e).with_data(json!({"txHash":hash}))),
            _ => Err(status_error(STX_008, hash, raw)),
        }
    }
}

async fn poll(
    tx: &TransactionEnvelope,
    rpc: &RpcClient,
    hash: &str,
    options: SendOptions,
) -> Result<Submission> {
    let started = Instant::now();
    let timeout = options.effective_timeout(tx, rpc.unix_seconds());
    loop {
        match rpc.get_transaction(hash).await? {
            TransactionStatus::Success(result) => return Ok(*result),
            TransactionStatus::Failed(raw) => return Err(failure(STX_010, tx, hash, raw)),
            TransactionStatus::NotFound(raw) => {
                let Some(delay) =
                    crate::kernel::polling_delay(timeout, started.elapsed(), options.wait_interval)
                else {
                    return Err(status_error(STX_011, hash, raw));
                };
                sleep(delay).await
            }
        }
    }
}

/// The initial RPC acknowledgement. Only PENDING begins confirmation polling.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SendTransactionStatus {
    /// Accepted for processing. Poll by hash to find the eventual result.
    Pending,
    /// The node already knows the transaction.
    Duplicate,
    /// The node declined it temporarily. The SDK leaves retry decisions to the caller.
    TryAgainLater,
    /// The node rejected the transaction and may supply a result XDR.
    Error,
}
impl SendTransactionStatus {
    /// Return None for missing, malformed or unrecognized status values.
    pub fn from_response(response: &Value) -> Option<Self> {
        serde::Deserialize::deserialize(&response["status"]).ok()
    }
}

fn check_pending(tx: &TransactionEnvelope, hash: &str, raw: Value) -> Result<()> {
    if raw.get("hash").is_some_and(|value| value != hash) {
        return Err(status_error(STX_008, hash, raw)
            .with_details("RPC hash differs from submitted transaction"));
    }
    use SendTransactionStatus::*;
    match SendTransactionStatus::from_response(&raw) {
        Some(Pending) => Ok(()),
        Some(Duplicate) => Err(status_error(STX_005, hash, raw)),
        Some(TryAgainLater) => Err(status_error(STX_006, hash, raw)),
        Some(Error) => Err(failure(STX_007, tx, hash, raw)),
        None => Err(status_error(STX_008, hash, raw)),
    }
}
/// Reconcile an uncertain submission by its locally computed hash.
/// The original signed envelope is never submitted again.
pub async fn reconcile_transaction(
    tx: &TransactionEnvelope,
    rpc: &RpcClient,
    passphrase: &str,
    options: SendOptions,
) -> Result<Submission> {
    options.validate()?;
    let hash = hex::encode(signer::transaction_hash(tx, passphrase)?);
    poll(tx, rpc, &hash, options).await
}
/// Submit once, then poll PENDING until completion. A timeout or transport
/// error carries the local transaction hash for later reconciliation.
pub async fn send_transaction(
    tx: &TransactionEnvelope,
    rpc: &RpcClient,
    passphrase: &str,
    options: SendOptions,
) -> Result<Submission> {
    options.validate()?;
    let (encoded, hash) = encode(tx, passphrase).map_err(|e| STX_002.caused_by(e))?;
    let raw = rpc
        .request("sendTransaction", json!({"transaction":encoded}))
        .await
        .map_err(|e| STX_002.caused_by(e).with_data(json!({"txHash":hash})))?;
    check_pending(tx, &hash, raw)?;
    poll(tx, rpc, &hash, options).await
}
fn encode(tx: &TransactionEnvelope, passphrase: &str) -> Result<(String, String)> {
    let hash = signer::transaction_hash(tx, passphrase).map(hex::encode)?;
    wire::base64(tx).map(|xdr| (xdr, hash))
}
impl Client {
    /// Submit this signed envelope once and wait using the default confirmation policy.
    pub async fn send(&self, tx: &TransactionEnvelope) -> Result<Submission> {
        send_transaction(tx, self.rpc(), self.passphrase(), SendOptions::default()).await
    }
    /// Poll by the envelope’s network-bound hash without submitting it again.
    pub async fn reconcile(
        &self,
        tx: &TransactionEnvelope,
        options: SendOptions,
    ) -> Result<Submission> {
        reconcile_transaction(tx, self.rpc(), self.passphrase(), options).await
    }
}
