//! Historical Stellar RPC operation IDs and one-based SEP-35 IDs.
//!
//! The two encodings differ by one. Parsing an RPC ID accepts reserved values
//! used in cursors, while constructing an ID requires a real operation.
use crate::{
    ColibriError, Result,
    error::codes::*,
    kernel::{PositionError, pack, unpack},
};
use serde_json::json;
use std::{fmt, str::FromStr};

/// Ledger coordinates obtained by unpacking an operation identifier.
#[derive(Debug, Eq, PartialEq, Copy, Clone, Ord, PartialOrd, Hash)]
pub struct Position {
    /// Ledger sequence in the high 31 bits.
    pub ledger_sequence: u32,
    /// Transaction ordinal within that ledger.
    pub transaction_order: u32,
    /// Operation ordinal within the transaction.
    pub operation_index: u32,
}
fn position(raw: u64, sep35: bool) -> Position {
    let (ledger_sequence, transaction_order, operation_index) = unpack(raw, sep35);
    Position {
        ledger_sequence,
        transaction_order,
        operation_index,
    }
}
fn create(ledger: u32, tx: u32, op: u32, sep35: bool) -> Result<u64> {
    pack(ledger, tx, op, sep35).map_err(|reason| match reason {
        PositionError::Ledger => TOID_001
            .error(format!(
                "Ledger sequence out of range: {ledger} (max 2,147,483,647)"
            ))
            .with_data(json!({"ledgerSequence":ledger})),
        PositionError::Transaction => TOID_002
            .error(format!(
                "Transaction order out of range: {tx} (1-1,048,575)"
            ))
            .with_data(json!({"transactionOrder":tx})),
        PositionError::Operation => TOID_003
            .error(format!("Operation index out of range: {op} (1-4,095)"))
            .with_data(json!({"operationIndex":op})),
    })
}
fn invalid(id: &str) -> ColibriError {
    TOID_004
        .error(format!("Invalid TOID: {id}"))
        .with_data(json!({"toid": id}))
}
fn parse(id: &str) -> Result<u64> {
    if !id.bytes().all(|b| b.is_ascii_digit()) {
        return Err(invalid(id));
    }
    id.parse::<u64>()
        .ok()
        .filter(|v| *v <= i64::MAX as u64)
        .ok_or_else(|| invalid(id))
}
/// True for an unsigned decimal historical ID within the signed 64-bit range.
pub fn is_toid(id: &str) -> bool {
    parse(id).is_ok()
}

macro_rules! id {
    ($name:ident, $sep:literal, $doc:literal) => {
        #[doc=$doc]
        #[derive(Debug, Eq, PartialEq, Copy, Clone, Ord, PartialOrd, Hash)]
        pub struct $name(u64);
        impl $name {
            /// All arguments are one-based except the ledger, which can be zero.
            pub fn new(ledger: u32, transaction_order: u32, operation_index: u32) -> Result<Self> {
                create(ledger, transaction_order, operation_index, $sep).map(Self)
            }
            /// Recover the ledger, transaction order and one-based operation index.
            pub fn position(self) -> Position {
                position(self.0, $sep)
            }
            /// Return the packed integer before decimal formatting.
            pub const fn value(self) -> u64 {
                self.0
            }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{:019}", self.0)
            }
        }
        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(
                &self,
                s: S,
            ) -> std::result::Result<S::Ok, S::Error> {
                s.collect_str(self)
            }
        }
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(
                d: D,
            ) -> std::result::Result<Self, D::Error> {
                String::deserialize(d)?
                    .parse()
                    .map_err(serde::de::Error::custom)
            }
        }
    };
}
id!(
    Toid,
    false,
    "A historical ID whose low bits store the zero-based operation index."
);
id!(
    Sep35OperationId,
    true,
    "An ID whose low bits store the one-based operation index."
);
impl FromStr for Toid {
    type Err = ColibriError;
    fn from_str(id: &str) -> Result<Self> {
        parse(id).map(Self)
    }
}
impl FromStr for Sep35OperationId {
    type Err = ColibriError;
    fn from_str(id: &str) -> Result<Self> {
        let result = Self(parse(id)?);
        let p = result.position();
        if p.transaction_order == 0 || p.operation_index == 0 {
            return Err(invalid(id));
        }
        Ok(result)
    }
}
impl From<Sep35OperationId> for Toid {
    fn from(id: Sep35OperationId) -> Self {
        Self(id.0 - 1)
    }
}
impl TryFrom<Toid> for Sep35OperationId {
    type Error = ColibriError;
    fn try_from(id: Toid) -> Result<Self> {
        let p = id.position();
        Self::new(p.ledger_sequence, p.transaction_order, p.operation_index)
    }
}
