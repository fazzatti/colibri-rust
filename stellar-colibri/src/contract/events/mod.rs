//! Decode declared Soroban events using an immutable contract ABI. An event
//! may conform to more than one declaration, including distinct names. Select
//! a specific occurrence to disambiguate. The wire event remains borrowed.
use crate::{
    ColibriError, Contract, Result, SorobanValue, Spec, Symbol,
    error::codes::*,
    event::{Event, EventData, EventFilter, EventType, Segment, TopicFilter},
    spec::{BoundValue, Codec, StructFields},
    values,
    xdr::*,
};
use serde_json::{Map, Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
mod definition;
mod filter;
mod registry;
pub use definition::*;
pub use registry::*;

/// Controls for binding and decoding spec-declared events.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ContractEventOptions {
    /// Restrict matching and generated filters to one emitting contract.
    pub contract_id: Option<ContractId>,
    /// Field evolution policy for the event’s top-level data.
    pub data_fields: StructFields,
    /// Field evolution policy for nested user-defined structures.
    pub struct_fields: StructFields,
}
/// Validate a value using the same transitive ABI checks as event fields.
pub fn validate_event_value(spec: &Spec, raw: &ScVal, ty: &ScSpecTypeDef) -> Result<()> {
    if let ScSpecTypeDef::Udt(t) = ty
        && matches!(
            spec.find_type(&t.name.to_utf8_string_lossy()),
            Ok(ScSpecEntry::UdtErrorEnumV0(_))
        )
    {
        return Err(CEV_001.error("Event error fields must use the Error arm"));
    }
    spec.codec(ty)
        .and_then(|codec| codec.validate(raw))
        .map_err(|err| CEV_001.caused_by(err))
}

/// Common access to the emitter and kind of a protocol or RPC event.
pub trait EventSource: EventData {
    /// Whether this event was classified as a contract event.
    fn is_contract_event(&self) -> bool;
    /// Borrow the emitter address if present.
    fn contract_id(&self) -> Option<&ContractId>;
}
impl EventSource for Event {
    fn is_contract_event(&self) -> bool {
        self.event_type == EventType::Contract
    }
    fn contract_id(&self) -> Option<&ContractId> {
        self.contract_id.as_ref()
    }
}
impl EventSource for ContractEvent {
    fn is_contract_event(&self) -> bool {
        self.type_ == ContractEventType::Contract
    }
    fn contract_id(&self) -> Option<&ContractId> {
        self.contract_id.as_ref()
    }
}

/// Topic and data fields keyed by their original ABI names.
pub type Fields = Map<String, Value>;
/// A custom decoder can report a mismatch with `CEV_003`. Other failures
/// propagate unchanged, including through optional decoding.
pub trait EventDecoder {
    /// Decode a matching event or report a typed mismatch.
    fn decode(&self, event: &dyn EventSource) -> Result<Fields>;
    /// Convert only `CEV_003` mismatches to `None`, preserving operational errors.
    fn try_decode(&self, event: &dyn EventSource) -> Result<Option<Fields>> {
        optional(self.decode(event))
    }
}
fn optional<T>(result: Result<T>) -> Result<Option<T>> {
    match result {
        Ok(fields) => Ok(Some(fields)),
        Err(e) if e.is(CEV_003) => Ok(None),
        Err(e) => Err(e),
    }
}

/// Original event, uniquely resolved declaration and decoded named fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedEvent<'a, E = Event> {
    /// Borrowed input retaining ledger and transaction information.
    pub event: &'a E,
    /// Exact declaration selected by the decoder.
    pub binding: ContractEventBinding,
    /// Named values from both topics and event data.
    pub fields: Fields,
}
impl<E> DecodedEvent<'_, E> {
    /// Borrow a decoded value by its original field name.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.fields.get(key)
    }
}
impl<E> std::ops::Deref for DecodedEvent<'_, E> {
    type Target = E;
    fn deref(&self) -> &E {
        self.event
    }
}

impl Contract {
    /// Take a cheap, stable snapshot of the declared events. Updating the spec
    /// or binding invalidates the cache without changing an existing snapshot.
    pub fn events(&self) -> Result<Arc<ContractEventRegistry>> {
        let spec = self.spec()?;
        self.registry
            .get_or_init(|| {
                ContractEventRegistry::new(
                    spec,
                    ContractEventOptions {
                        contract_id: self.id.clone(),
                        ..Default::default()
                    },
                )
                .map(Arc::new)
            })
            .clone()
    }
    /// Ensure a contract spec is loaded and return its shared declaration registry.
    pub async fn load_events(&mut self) -> Result<Arc<ContractEventRegistry>> {
        self.ensure_spec().await?;
        self.events()
    }
}
