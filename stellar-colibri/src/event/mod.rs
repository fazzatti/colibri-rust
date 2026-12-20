//! RPC and ledger-close events. Keep the original values for exact wire-type checks,
//! use the parsed projection for inspection, or decode a known event schema.
use crate::{
    ColibriError, Result, Toid,
    error::codes::*,
    values::{self, Parsed},
    wire,
    xdr::*,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::str::FromStr;
mod id;
pub use id::*;
mod filter;
pub use filter::*;
/// Kind of event exposed by the RPC event reader.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EventType {
    /// Contract-defined event.
    Contract,
    /// Host or protocol event.
    System,
}
impl FromStr for EventType {
    type Err = ColibriError;
    fn from_str(name: &str) -> Result<Self> {
        match name {
            "contract" => Ok(Self::Contract),
            "system" => Ok(Self::System),
            _ => Err(EVT_003.data(json!({"eventType":name}))),
        }
    }
}
impl TryFrom<ContractEventType> for EventType {
    type Error = ColibriError;
    fn try_from(t: ContractEventType) -> Result<Self> {
        match t {
            ContractEventType::Contract => Ok(Self::Contract),
            ContractEventType::System => Ok(Self::System),
            ContractEventType::Diagnostic => Err(EVT_003.data(json!({"eventType":"diagnostic"}))),
        }
    }
}

/// The `getEvents` response before decoding the XDR fields.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EventResponse {
    /// Textual event cursor from RPC.
    pub id: String,
    /// Server’s event classification.
    #[serde(rename = "type")]
    pub event_type: String,
    /// Ledger containing this event.
    pub ledger: u32,
    /// Server’s close-time representation.
    pub ledger_closed_at: String,
    /// Transaction position supplied by the server.
    pub transaction_index: u32,
    /// Operation position supplied by the server.
    pub operation_index: u32,
    /// Some RPC deployments omit this field. Absence is not a failed call.
    pub in_successful_contract_call: Option<bool>,
    /// Transaction hash reported for this event.
    pub tx_hash: String,
    /// Optional encoded C address.
    pub contract_id: Option<String>,
    /// Topics encoded as individual base64 Soroban values.
    #[serde(default, deserialize_with = "crate::rpc::nullable_vec")]
    pub topic: Vec<String>,
    /// Base64 XDR event data.
    pub value: String,
}
/// Decoded event retaining the original RPC location and precise XDR types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// Typed cursor containing historical operation and event coordinates.
    pub id: EventId,
    /// Contract or system classification.
    pub event_type: EventType,
    /// Ledger in which the event was emitted.
    pub ledger: u32,
    /// Close time preserved in the event source’s representation.
    pub ledger_closed_at: String,
    /// Transaction position in the ledger.
    pub transaction_index: u32,
    /// Operation position within the transaction.
    pub operation_index: u32,
    /// Some RPC deployments omit this field. Absence is not a failed call.
    pub in_successful_contract_call: Option<bool>,
    /// Hash of the transaction that emitted the event.
    pub tx_hash: String,
    /// Contract responsible for the event, when available.
    pub contract_id: Option<ContractId>,
    /// Ordered topics retaining symbol, string and integer discriminants.
    pub scval_topics: Vec<ScVal>,
    /// Raw event data value.
    pub scval_value: ScVal,
}
impl Event {
    /// Validate the cursor and emitter and decode each Soroban value.
    pub fn from_event_response(raw: EventResponse) -> Result<Self> {
        let event_type = raw.event_type.parse()?;
        let contract_id = raw
            .contract_id
            .filter(|s| !s.is_empty())
            .map(|s| {
                s.parse()
                    .map_err(|e| EVT_001.data(json!({"contractId":s})).with_cause(e))
            })
            .transpose()?;
        let id = raw
            .id
            .parse()
            .map_err(|e| EVT_002.data(json!({"eventId":raw.id})).with_cause(e))?;
        let scval_topics = raw
            .topic
            .into_iter()
            .map(wire::from_base64)
            .collect::<Result<_>>()?;
        let scval_value = wire::from_base64(raw.value)?;
        Ok(Self {
            id,
            event_type,
            ledger: raw.ledger,
            ledger_closed_at: raw.ledger_closed_at,
            transaction_index: raw.transaction_index,
            operation_index: raw.operation_index,
            in_successful_contract_call: raw.in_successful_contract_call,
            tx_hash: raw.tx_hash,
            contract_id,
            scval_topics,
            scval_value,
        })
    }
    /// Parse a JSON object returned by `getEvents`.
    pub fn from_json(value: Value) -> Result<Self> {
        crate::rpc::decode(value).and_then(Self::from_event_response)
    }
    /// Project all topics to convenient dynamic values.
    pub fn topics(&self) -> Vec<Parsed> {
        values::parse_scvals(&self.scval_topics)
    }
    /// Project the payload to a dynamic value.
    pub fn value(&self) -> Parsed {
        values::parse_scval(&self.scval_value)
    }
    /// Apply the same alternative filters used for RPC queries to this local event.
    pub fn matches(&self, filters: &[EventFilter]) -> Result<bool> {
        is_included_in_filters(
            filters,
            Some(self.event_type),
            self.contract_id.as_ref(),
            Some(&self.scval_topics),
        )
    }
}

/// A schema can decode RPC events, operation events and diagnostic payloads
/// without copying the original data or making up an RPC cursor.
pub trait EventData {
    /// Borrow the event topics without converting them.
    fn scval_topics(&self) -> &[ScVal];
    /// Borrow the original data value.
    fn scval_value(&self) -> &ScVal;
}
impl EventData for Event {
    fn scval_topics(&self) -> &[ScVal] {
        &self.scval_topics
    }
    fn scval_value(&self) -> &ScVal {
        &self.scval_value
    }
}
impl EventData for ContractEvent {
    fn scval_topics(&self) -> &[ScVal] {
        let ContractEventBody::V0(body) = &self.body;
        &body.topics
    }
    fn scval_value(&self) -> &ScVal {
        let ContractEventBody::V0(body) = &self.body;
        &body.data
    }
}
/// Dynamic event fields shared by protocol events and host diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedEvent {
    /// Full protocol event type, including diagnostic events.
    pub event_type: ContractEventType,
    /// Emitting contract if identified.
    pub contract_id: Option<ContractId>,
    /// Decoded topics.
    pub topics: Vec<Parsed>,
    /// Decoded event data.
    pub data: Parsed,
    /// Host success indicator, present when the source is a diagnostic event.
    pub in_successful_contract_call: Option<bool>,
}
impl From<&ContractEvent> for ParsedEvent {
    fn from(event: &ContractEvent) -> Self {
        Self {
            event_type: event.type_,
            contract_id: event.contract_id.clone(),
            topics: values::parse_scvals(event.scval_topics()),
            data: values::parse_scval(event.scval_value()),
            in_successful_contract_call: None,
        }
    }
}
impl From<&DiagnosticEvent> for ParsedEvent {
    fn from(event: &DiagnosticEvent) -> Self {
        Self {
            in_successful_contract_call: Some(event.in_successful_contract_call),
            ..Self::from(&event.event)
        }
    }
}
/// Project an optional event list while preserving the distinction between missing and
/// empty.
pub fn parse_events<'a, T>(events: Option<&'a [T]>) -> Option<Vec<ParsedEvent>>
where
    ParsedEvent: From<&'a T>,
{
    events.map(|items| items.iter().map(ParsedEvent::from).collect())
}
mod template;
pub use template::*;
mod ledger;
pub use ledger::*;
mod standards;
pub use standards::*;
