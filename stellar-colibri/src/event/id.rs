use super::*;
use std::fmt;

/// A historical TOID and a zero-based event index, ordered as on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventId {
    toid: Toid,
    index: u64,
}
impl EventId {
    /// The constructor takes the one-based ordinal. RPC encodes the suffix starting at zero.
    pub fn new(toid: Toid, event_number: i64) -> Result<Self> {
        if !(1..=9_999_999_999).contains(&event_number) {
            return Err(EVI_001.data(json!({"eventIndex":event_number})));
        }
        Ok(Self {
            toid,
            index: (event_number - 1) as u64,
        })
    }
    /// Encode a ledger sequence and one-based transaction, operation and event ordinals.
    pub fn from_parts(
        ledger_sequence: u32,
        transaction_order: u32,
        operation_index: u32,
        event_number: i64,
    ) -> Result<Self> {
        Toid::new(ledger_sequence, transaction_order, operation_index)
            .and_then(|id| Self::new(id, event_number))
    }
    /// Return the historical operation identifier without its event suffix.
    pub const fn toid(self) -> Toid {
        self.toid
    }
    /// Recover the operation’s ledger and transaction coordinates.
    pub fn position(self) -> crate::toid::Position {
        self.toid.position()
    }
    /// The zero-based number used in the RPC cursor. Parsing accepts all ten-digit suffixes.
    pub const fn event_index(self) -> u64 {
        self.index
    }
}
impl fmt::Display for EventId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{:010}", self.toid, self.index)
    }
}
impl FromStr for EventId {
    type Err = ColibriError;
    fn from_str(text: &str) -> Result<Self> {
        let invalid = || EVI_002.data(json!({"eventId":text}));
        let (toid, index) = text.split_once('-').ok_or_else(invalid)?;
        if toid.len() != 19 || index.len() != 10 || !index.bytes().all(|b| b.is_ascii_digit()) {
            return Err(invalid());
        }
        let toid = toid.parse::<Toid>().map_err(|_| invalid())?;
        Ok(Self {
            toid,
            index: index.parse().expect("ten decimal digits fit in u64"),
        })
    }
}
impl Serialize for EventId {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}
impl<'de> Deserialize<'de> for EventId {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        String::deserialize(d)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}
/// Validate a complete RPC event cursor.
pub fn is_event_id(id: &str) -> bool {
    id.parse::<EventId>().is_ok()
}
