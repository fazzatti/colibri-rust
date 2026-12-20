//! Exact exchange prices, order book operations and constant-product pools.
use crate::{
    Amount, ClassicInvocation, ClassicOutcome, ClassicTransactionPipeline, Client, ColibriError,
    ErrorCode, NetworkConfig, Result, TransactionConfig, TransactionPlugin,
    asset::{self, ClassicAmount},
    error::codes::*,
    hash, kernel,
    ledger::{Entry, TypedLedgerKey, keys},
    wire,
    xdr::*,
};
use serde_json::json;
mod pool;
mod price;
mod sdex;
pub use pool::*;
pub use price::*;
pub use sdex::*;

fn transport(error: ColibriError, code: ErrorCode) -> ColibriError {
    if error.code.starts_with("LDE_") {
        error
    } else {
        code.caused_by(error)
    }
}
