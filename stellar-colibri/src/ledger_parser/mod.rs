//! Lazy RPC ledger parsing with borrowed transaction and operation views.
//!
//! Without a network identity only the processing results are available.
//! With a passphrase, transaction hashes establish a one-to-one association
//! between those results and the transaction set, including parallel phases.
use crate::{
    Result,
    error::codes::*,
    hash, transaction as tx, wire,
    xdr::{self, *},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fmt,
    sync::{Arc, LazyLock, OnceLock},
};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

mod matching;
pub use matching::{match_transaction_envelopes, transaction_envelopes};
mod views;
pub use views::{LedgerOperation, LedgerTransaction};
/// Short name for a borrowed transaction in a decoded ledger.
pub type Transaction<'a> = LedgerTransaction<'a>;
/// Short name for a borrowed operation in a decoded transaction.
pub type Operation<'a> = LedgerOperation<'a>;
mod bodies;
pub use bodies::{decode_envelope, decode_operation, operation_body, operation_type};

/// The base64 form returned by `getLedgers`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpcLedgerEntry {
    /// Positive ledger sequence supplied by RPC.
    pub sequence: u32,
    /// Ledger identity in hexadecimal.
    pub hash: String,
    /// Unix close time as a decimal string.
    pub ledger_close_time: String,
    /// Base64 XDR ledger header history entry.
    pub header_xdr: String,
    /// Base64 XDR close metadata.
    pub metadata_xdr: String,
}
type Deferred<T> = LazyLock<Result<T>, Box<dyn FnOnce() -> Result<T> + Send + Sync>>;
struct Inner {
    sequence: u32,
    hash: String,
    closed_at: OffsetDateTime,
    network: Option<[u8; 32]>,
    header: Deferred<LedgerHeaderHistoryEntry>,
    meta: Deferred<LedgerCloseMeta>,
    order: OnceLock<Result<Vec<usize>>>,
}
/// Clones share lazy XDR and the association index. Decoding releases the input
/// base64 string, and errors are cached just like successful results.
#[derive(Clone)]
pub struct Ledger(Arc<Inner>);
impl fmt::Debug for Ledger {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Ledger")
            .field("sequence", &self.0.sequence)
            .field("hash", &self.0.hash)
            .finish_non_exhaustive()
    }
}
fn network(passphrase: Option<&str>) -> Result<Option<[u8; 32]>> {
    if passphrase == Some("") {
        Err(LDP_014.failure())
    } else {
        Ok(passphrase.map(hash))
    }
}
fn timestamp(seconds: &str) -> Result<OffsetDateTime> {
    let seconds = seconds.parse::<i64>().map_err(|e| LDP_001.caused_by(e))?;
    OffsetDateTime::from_unix_timestamp(seconds).map_err(|e| LDP_001.caused_by(e))
}
/// Decode a base64 ledger with a configurable byte limit, capped by the
/// process-wide XDR bound. Reject oversized responses before allocating.
pub fn decode_metadata_base64(text: &str, limit: usize) -> Result<LedgerCloseMeta> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let limit = limit.min(wire::MAX_XDR_BYTES);
    if text.len() > limit.div_ceil(3) * 4 {
        return Err(LDP_003.error("Ledger exceeds XDR size limit"));
    }
    let bytes = STANDARD.decode(text).map_err(|e| LDP_003.caused_by(e))?;
    if bytes.len() > limit {
        return Err(LDP_003.error("Decoded ledger exceeds byte limit"));
    }
    decode_metadata(&bytes)
}
/// Decode binary V0, V1 or V2 close metadata and distinguish unsupported versions.
pub fn decode_metadata(bytes: &[u8]) -> Result<LedgerCloseMeta> {
    if let Some(raw) = bytes.first_chunk::<4>() {
        let version = i32::from_be_bytes(*raw);
        if !(0..=2).contains(&version) {
            return Err(LDP_004.data(json!({"version":version})));
        }
    }
    wire::decode(bytes).map_err(|e| LDP_003.caused_by(e))
}
impl Ledger {
    /// Parse a `getLedgers` row with a string or numeric close time.
    pub fn from_json(mut entry: Value, passphrase: Option<&str>) -> Result<Self> {
        if let Some(seconds) = entry.get("ledgerCloseTime").and_then(Value::as_u64) {
            entry["ledgerCloseTime"] = Value::String(seconds.to_string())
        }
        let entry = serde_json::from_value(entry).map_err(|e| LDP_001.caused_by(e))?;
        Self::from_entry(entry, passphrase)
    }
    /// Retain the header and metadata for lazy decoding. Provide a passphrase to match
    /// transaction envelopes by hash.
    pub fn from_entry(entry: RpcLedgerEntry, passphrase: Option<&str>) -> Result<Self> {
        let RpcLedgerEntry {
            sequence,
            hash,
            ledger_close_time,
            header_xdr,
            metadata_xdr,
        } = entry;
        Self::new(
            sequence,
            hash,
            &ledger_close_time,
            passphrase,
            Box::new(move || wire::from_base64(header_xdr).map_err(|e| LDP_002.caused_by(e))),
            Box::new(move || decode_metadata_base64(&metadata_xdr, wire::MAX_XDR_BYTES)),
        )
    }
    /// Accept native parts directly, deriving the ledger identity from the header.
    pub fn from_native(
        header: LedgerHeaderHistoryEntry,
        meta: LedgerCloseMeta,
        passphrase: Option<&str>,
    ) -> Result<Self> {
        Self::new(
            header.header.ledger_seq,
            hex::encode(header.hash.0),
            &header.header.scp_value.close_time.0.to_string(),
            passphrase,
            Box::new(move || Ok(header)),
            Box::new(move || Ok(meta)),
        )
    }
    /// Decode binary header and metadata inputs and derive the summary from the header.
    pub fn from_bytes(header: &[u8], meta: &[u8], passphrase: Option<&str>) -> Result<Self> {
        let header = wire::decode(header).map_err(|e| LDP_002.caused_by(e))?;
        Self::from_native(header, decode_metadata(meta)?, passphrase)
    }
    fn new(
        sequence: u32,
        hash: String,
        close: &str,
        passphrase: Option<&str>,
        header: Box<dyn FnOnce() -> Result<LedgerHeaderHistoryEntry> + Send + Sync>,
        meta: Box<dyn FnOnce() -> Result<LedgerCloseMeta> + Send + Sync>,
    ) -> Result<Self> {
        let network = network(passphrase)?;
        if sequence == 0 || hash.is_empty() || close.is_empty() {
            return Err(
                LDP_001.data(json!({"sequence":sequence,"hash":hash,"ledgerCloseTime":close}))
            );
        }
        Ok(Self(Arc::new(Inner {
            sequence,
            hash,
            closed_at: timestamp(close)?,
            network,
            header: LazyLock::new(header),
            meta: LazyLock::new(meta),
            order: OnceLock::new(),
        })))
    }
    /// Ledger sequence without forcing metadata decoding.
    pub fn sequence(&self) -> u32 {
        self.0.sequence
    }
    /// Borrow the hexadecimal ledger hash.
    pub fn hash(&self) -> &str {
        &self.0.hash
    }
    /// Unix time in whole seconds.
    pub fn ledger_close_time(&self) -> i64 {
        self.0.closed_at.unix_timestamp()
    }
    /// Close instant in UTC.
    pub fn closed_at(&self) -> OffsetDateTime {
        self.0.closed_at
    }
    /// Decode and borrow the cached header history entry.
    pub fn header_entry(&self) -> Result<&LedgerHeaderHistoryEntry> {
        self.0.header.as_ref().map_err(Clone::clone)
    }
    /// Borrow the network header without its outer hash.
    pub fn header(&self) -> Result<&LedgerHeader> {
        self.header_entry().map(|entry| &entry.header)
    }
    /// Decode and borrow the shared close metadata.
    pub fn meta(&self) -> Result<&LedgerCloseMeta> {
        self.0.meta.as_ref().map_err(Clone::clone)
    }
    /// Close metadata format version, independent of the network protocol version.
    pub fn version(&self) -> Result<i32> {
        self.meta().map(LedgerCloseMeta::discriminant)
    }
    /// Read the previous ledger’s hexadecimal hash from the header.
    pub fn previous_ledger_hash(&self) -> Result<String> {
        self.header().map(|h| hex::encode(h.previous_ledger_hash.0))
    }
    /// Total native supply in stroops at close.
    pub fn total_coins(&self) -> Result<i64> {
        self.header().map(|h| h.total_coins)
    }
    /// Fee pool balance in stroops at close.
    pub fn fee_pool(&self) -> Result<i64> {
        self.header().map(|h| h.fee_pool)
    }
    /// Protocol version recorded in the header.
    pub fn protocol_version(&self) -> Result<u32> {
        self.header().map(|h| h.ledger_version)
    }
    /// Produce a ledger summary, decoding the header and counting transactions on demand.
    pub fn to_json(&self) -> Result<Value> {
        let header = self.header()?;
        let version = self.version()?;
        let count = self.transaction_count()?;
        let closed = self
            .closed_at()
            .format(&Rfc3339)
            .map_err(|e| LDP_001.caused_by(e))?;
        Ok(
            json!({"sequence":self.sequence(),"hash":self.hash(),"ledgerCloseTime":self.ledger_close_time().to_string(),
   "closedAt":closed.replace('Z',".000Z"),"version":format!("v{version}"),"protocolVersion":header.ledger_version,
   "transactionCount":count,"totalCoins":header.total_coins.to_string(),"feePool":header.fee_pool.to_string(),"previousLedgerHash":hex::encode(header.previous_ledger_hash.0)}),
        )
    }
}
