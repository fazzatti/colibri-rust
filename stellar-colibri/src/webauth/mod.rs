//! SEP-10 and SEP-45 authentication for applications and wallet backends.
//!
//! Wallet secrets stay behind signer interfaces. Credentials returned by
//! an anchor are bearer tokens. Do not log them or use decoded JWT claims
//! for authorization without independent verification by the issuer.
use crate::{
    ColibriError, Result,
    error::codes::*,
    http::{self, HttpClient, Url},
    transaction::unix_seconds,
};
use serde_json::{Value, json};
use std::time::Duration;

mod transport;
pub use transport::*;
mod token;
pub use token::*;

/// Authentication protocol selected from the caller’s address.
#[derive(Debug, Copy, Clone, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    /// Transaction challenge for a native or muxed account.
    Sep10,
    /// Authorization-entry challenge for a contract account.
    Sep45,
}

enum Principal {
    Account(crate::MuxedAccount),
    Contract(crate::ContractId),
}
impl Principal {
    fn parse(account: &str) -> Result<Self> {
        let prefix = account.chars().next();
        let invalid = || WEBAUTH_INVALID_ACCOUNT.data(json!({"prefix":prefix}));
        match prefix {
            Some('G' | 'M') => account.parse().map(Self::Account).map_err(|_| invalid()),
            Some('C') => account.parse().map(Self::Contract).map_err(|_| invalid()),
            _ => Err(WEBAUTH_UNSUPPORTED_ACCOUNT.data(json!({"prefix":prefix}))),
        }
    }
    fn protocol(&self) -> Protocol {
        match self {
            Self::Account(_) => Protocol::Sep10,
            Self::Contract(_) => Protocol::Sep45,
        }
    }
}
/// Route a valid G or M address to SEP-10 and a valid C address to SEP-45.
pub fn protocol_for_account(account: &str) -> Result<Protocol> {
    Principal::parse(account).map(|principal| principal.protocol())
}
/// Preserve the causal chain alongside the protocol, without copying signed
/// requests or response tokens to diagnostics.
fn context(error: ColibriError, protocol: Protocol) -> ColibriError {
    let mut meta = error.meta.clone().unwrap_or_default();
    meta["protocol"] = json!(protocol);
    error.with_meta(meta)
}
mod options;
pub use options::*;
pub mod sep10;
pub use sep10::*;
pub mod sep45;
pub use sep45::*;
mod client;
pub use client::*;
