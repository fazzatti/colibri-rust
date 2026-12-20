//! Stellar Asset Contract and SEP-41 events, including CAP-67 muxed transfers.
use super::*;
use crate::{
    ErrorCode, asset,
    values::{SorobanValue, Symbol},
};
use ScValType as T;
use std::{collections::BTreeMap, ops::Deref};

/// Typed SEP-41 events with support for application extensions.
pub mod sep41 {
    /// SEP-41 revision used by the event schemas.
    pub const VERSION: &str = "0.5.2";
    /// Allowance set by a token owner.
    pub type ApproveEvent = super::Sep41<super::Approve>;
    /// Units destroyed by or for a holder.
    pub type BurnEvent = super::Sep41<super::Burn>;
    /// Units reclaimed from a holder.
    pub type ClawbackEvent = super::Sep41<super::Clawback>;
    /// Token transfer with optional destination identifier.
    pub type TransferEvent = super::Sep41<super::Transfer>;
    /// Newly issued tokens, possibly with a destination identifier.
    pub type MintEvent = super::Sep41<super::Mint>;
}
/// Typed Stellar Asset Contract events including their final asset topic.
pub mod sac {
    /// Allowance event carrying the classic asset name.
    pub type ApproveEvent = super::Sac<super::Approve>;
    /// Burn event carrying the classic asset name.
    pub type BurnEvent = super::Sac<super::Burn>;
    /// Clawback event carrying the classic asset name.
    pub type ClawbackEvent = super::Sac<super::Clawback>;
    /// Transfer event carrying the classic asset name.
    pub type TransferEvent = super::Sac<super::Transfer>;
    /// Mint event carrying the classic asset name.
    pub type MintEvent = super::Sac<super::Mint>;
    /// Change of administrator for the asset contract.
    pub type SetAdminEvent = super::Sac<super::SetAdmin>;
    /// Change to a holder’s authorization.
    pub type SetAuthorizedEvent = super::Sac<super::SetAuthorized>;
}
/// Events with a map amount can carry an optional CAP-67 destination identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventMuxedId {
    /// A 64-bit destination identifier.
    Id(u64),
    /// A UTF-8 text identifier.
    Text(String),
    /// A 32-byte hash identifier.
    Hash([u8; 32]),
}
impl EventMuxedId {
    fn parse(raw: Option<ScVal>) -> Option<Option<Self>> {
        match raw {
            None | Some(ScVal::Void) => Some(None),
            Some(ScVal::U64(id)) => Some(Some(Self::Id(id))),
            Some(ScVal::String(v)) => String::from_utf8(v.0.into_vec())
                .ok()
                .map(Self::Text)
                .map(Some),
            Some(ScVal::Bytes(v)) => v.0.as_slice().try_into().ok().map(Self::Hash).map(Some),
            _ => None,
        }
    }
}
/// Detect a data map containing an integer amount. Full decoding also validates the
/// destination identifier.
pub fn is_event_muxed_data(value: &ScVal) -> bool {
    let ScVal::Map(Some(entries)) = value else {
        return false;
    };
    entries.iter().any(|e| {
        matches!(values::parse_scval(&e.key),Parsed::Text(key) if key=="amount")
            && is_wide(e.val.discriminant())
    })
}
/// These helpers apply to all parties, including spenders and administrators.
pub trait AddressKind {
    /// Whether this party is an ordinary Stellar account.
    fn is_account(&self) -> bool;
    /// Whether this party is a contract.
    fn is_contract(&self) -> bool;
}
impl AddressKind for ScAddress {
    fn is_account(&self) -> bool {
        matches!(self, ScAddress::Account(_))
    }
    fn is_contract(&self) -> bool {
        matches!(self, ScAddress::Contract(_))
    }
}
/// Application-specific map entries retaining their original Soroban values.
pub type EventExtensions = BTreeMap<String, ScVal>;
fn fields(data: &ScVal) -> Option<EventExtensions> {
    let entries = values::map_ref(data).ok()?;
    entries
        .iter()
        .map(|entry| {
            Symbol::from_scval(&entry.key)
                .ok()
                .map(|key| (key.to_string(), entry.val.clone()))
        })
        .collect()
}
fn amount(data: &ScVal, extensions: &mut EventExtensions) -> Option<i128> {
    if let ScVal::I128(v) = data {
        return Some(v.into());
    }
    *extensions = fields(data)?;
    let ScVal::I128(value) = extensions.remove("amount")? else {
        return None;
    };
    Some(i128::from(&value))
}
fn approve(data: &ScVal, extensions: &mut EventExtensions) -> Option<(i128, u32)> {
    if let ScVal::Vec(Some(v)) = data {
        let [ScVal::I128(n), ScVal::U32(until)] = v.as_slice() else {
            return None;
        };
        return Some((n.into(), *until));
    }
    let n = amount(data, extensions)?;
    let ScVal::U32(until) = extensions.remove("live_until_ledger")? else {
        return None;
    };
    Some((n, until))
}
fn address(raw: &ScVal) -> Option<ScAddress> {
    match raw {
        ScVal::Address(id) => Some(id.clone()),
        _ => match values::parse_scval(raw) {
            Parsed::Text(text) => text.parse().ok(),
            _ => None,
        },
    }
}
fn party(name: &str) -> SchemaField {
    SchemaField::new(name, T::Address)
}
fn units(name: &str) -> EventSchema {
    EventSchema::new(name, SchemaField::new("amount", T::I128))
}
/// The same native Rust payload can appear in a SAC event with an asset topic
/// or in a SEP-41 event with additional topics and application fields.
pub trait TokenEventData: Sized {
    /// Describe the topic and data layout shared by the token and asset decoders.
    fn schema() -> EventSchema;
    /// Read a matching event and collect any additional payload fields.
    fn decode(event: &dyn EventData, extensions: &mut EventExtensions) -> Option<Self>;
}
/// A standard token event that supports extension decoding.
pub trait Sep41EventData: TokenEventData {
    /// Event-specific error code for an application extension decoder failure.
    const EXTENSION_ERROR: ErrorCode;
}

/// Movement of token units from one address to another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfer {
    /// Address debited by the transfer.
    pub from: ScAddress,
    /// Address receiving the units.
    pub to: ScAddress,
    /// Integer units transferred before decimal formatting.
    pub amount: i128,
    /// Optional destination identifier carried in the data map.
    pub to_muxed_id: Option<EventMuxedId>,
}
impl TokenEventData for Transfer {
    fn schema() -> EventSchema {
        units("transfer").topic(party("from")).topic(party("to"))
    }
    fn decode(event: &dyn EventData, extra: &mut EventExtensions) -> Option<Self> {
        let [_, from, to, ..] = event.scval_topics() else {
            return None;
        };
        Some(Self {
            from: address(from)?,
            to: address(to)?,
            amount: amount(event.scval_value(), extra)?,
            to_muxed_id: EventMuxedId::parse(extra.remove("to_muxed_id"))?,
        })
    }
}
impl Sep41EventData for Transfer {
    const EXTENSION_ERROR: ErrorCode = EVT_009;
}
/// Issuance of new units to a recipient.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mint {
    /// Credited address.
    pub to: ScAddress,
    /// Number of units issued.
    pub amount: i128,
    /// Optional recipient identifier from the event data.
    pub to_muxed_id: Option<EventMuxedId>,
}
impl TokenEventData for Mint {
    fn schema() -> EventSchema {
        units("mint").topic(party("to"))
    }
    fn decode(event: &dyn EventData, extra: &mut EventExtensions) -> Option<Self> {
        let [_, to, ..] = event.scval_topics() else {
            return None;
        };
        Some(Self {
            to: address(to)?,
            amount: amount(event.scval_value(), extra)?,
            to_muxed_id: EventMuxedId::parse(extra.remove("to_muxed_id"))?,
        })
    }
}
impl Sep41EventData for Mint {
    const EXTENSION_ERROR: ErrorCode = EVT_012;
}
/// Destruction of existing token units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Burn {
    /// Debited owner.
    pub from: ScAddress,
    /// Number of units destroyed.
    pub amount: i128,
}
impl TokenEventData for Burn {
    fn schema() -> EventSchema {
        units("burn").topic(party("from"))
    }
    fn decode(event: &dyn EventData, extra: &mut EventExtensions) -> Option<Self> {
        let [_, from, ..] = event.scval_topics() else {
            return None;
        };
        Some(Self {
            from: address(from)?,
            amount: amount(event.scval_value(), extra)?,
        })
    }
}
impl Sep41EventData for Burn {
    const EXTENSION_ERROR: ErrorCode = EVT_011;
}
/// Administrative reclamation of a holder’s units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clawback {
    /// Holder from whom the units were reclaimed.
    pub from: ScAddress,
    /// Number of units reclaimed.
    pub amount: i128,
}
impl TokenEventData for Clawback {
    fn schema() -> EventSchema {
        units("clawback").topic(party("from"))
    }
    fn decode(event: &dyn EventData, extra: &mut EventExtensions) -> Option<Self> {
        Burn::decode(event, extra).map(|Burn { from, amount }| Self { from, amount })
    }
}
impl Sep41EventData for Clawback {
    const EXTENSION_ERROR: ErrorCode = EVT_013;
}
/// A spending allowance granted by a token owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Approve {
    /// Owner granting the allowance.
    pub from: ScAddress,
    /// Address permitted to spend on the owner’s behalf.
    pub spender: ScAddress,
    /// Allowed integer amount.
    pub amount: i128,
    /// Last ledger for which the allowance applies.
    pub live_until_ledger: u32,
}
impl TokenEventData for Approve {
    fn schema() -> EventSchema {
        EventSchema::new("approve", SchemaField::new("data", T::Vec))
            .topic(party("from"))
            .topic(party("spender"))
    }
    fn decode(event: &dyn EventData, extra: &mut EventExtensions) -> Option<Self> {
        let [_, from, spender, ..] = event.scval_topics() else {
            return None;
        };
        let (amount, live_until_ledger) = approve(event.scval_value(), extra)?;
        Some(Self {
            from: address(from)?,
            spender: address(spender)?,
            amount,
            live_until_ledger,
        })
    }
}
impl Sep41EventData for Approve {
    const EXTENSION_ERROR: ErrorCode = EVT_010;
}
/// Change of an asset contract’s administrator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetAdmin {
    /// Administrator before the change.
    pub admin: ScAddress,
    /// Administrator after the change.
    pub new_admin: ScAddress,
}
impl TokenEventData for SetAdmin {
    fn schema() -> EventSchema {
        EventSchema::new("set_admin", party("newAdmin")).topic(party("admin"))
    }
    fn decode(event: &dyn EventData, _: &mut EventExtensions) -> Option<Self> {
        let [_, admin, ..] = event.scval_topics() else {
            return None;
        };
        Some(Self {
            admin: address(admin)?,
            new_admin: address(event.scval_value())?,
        })
    }
}
/// Change of permission to use an asset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetAuthorized {
    /// Account or contract whose permission changed.
    pub account: ScAddress,
    /// True when authorization was granted.
    pub authorize: bool,
}
impl TokenEventData for SetAuthorized {
    fn schema() -> EventSchema {
        EventSchema::new("set_authorized", SchemaField::new("authorize", T::Bool))
            .topic(party("account"))
    }
    fn decode(event: &dyn EventData, _: &mut EventExtensions) -> Option<Self> {
        let [_, who, ..] = event.scval_topics() else {
            return None;
        };
        let ScVal::Bool(authorize) = event.scval_value() else {
            return None;
        };
        Some(Self {
            account: address(who)?,
            authorize: *authorize,
        })
    }
}

fn decode<T: TokenEventData>(
    schema: EventSchema,
    event: &dyn EventData,
) -> Result<(T, EventExtensions)> {
    if !schema.is(event) {
        return Err(schema.mismatch());
    }
    let mut extensions = EventExtensions::new();
    T::decode(event, &mut extensions)
        .map(|value| (value, extensions))
        .ok_or_else(|| EVT_007.data(json!({"eventName":schema.name})))
}

/// SEP-41 event with typed standard fields and independently accessible extensions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sep41<T> {
    /// Standard event payload.
    pub data: T,
    extensions: EventExtensions,
}
impl<T> Deref for Sep41<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.data
    }
}
impl<T: Sep41EventData> Sep41<T> {
    /// Build the strict prefix schema, permitting additional topics and map payloads.
    pub fn schema() -> EventSchema {
        let mut schema = T::schema().strict().prefix();
        schema.value.alternate_types.push(ScValType::Map);
        schema
    }
    /// Encode named standard topics and permit trailing extension topics.
    pub fn to_topic_filter(args: &[(&str, ScVal)]) -> Result<TopicFilter> {
        Self::schema().to_topic_filter(args)
    }
    /// Decode required fields and preserve any additional values.
    pub fn from_event(event: &dyn EventData) -> Result<Self> {
        decode(Self::schema(), event).map(|(data, extensions)| Self { data, extensions })
    }
    /// Attempt decoding, returning `None` for a mismatch or invalid payload.
    pub fn try_from_event(event: &dyn EventData) -> Option<Self> {
        Self::from_event(event).ok()
    }
    /// Whether the full event can be decoded as this token type.
    pub fn is(event: &dyn EventData) -> bool {
        Self::try_from_event(event).is_some()
    }
    /// The original XDR, including nonstandard values. Standard fields have been removed.
    pub fn extensions(&self) -> &EventExtensions {
        &self.extensions
    }
    /// Interpret application fields and preserve a decoder failure as a typed source.
    pub fn decode_extensions<U, E: std::error::Error + Send + Sync + 'static>(
        &self,
        decoder: impl FnOnce(&EventExtensions) -> std::result::Result<U, E>,
    ) -> Result<U> {
        decoder(&self.extensions).map_err(|cause|T::EXTENSION_ERROR.caused_by(cause).with_data(json!({"eventName":T::schema().name,"extensionKeys":self.extensions.keys().collect::<Vec<_>>()})))
    }
}
/// Stellar Asset Contract event retaining the asset name supplied by the emitter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sac<T> {
    /// Typed event payload.
    pub data: T,
    /// Asset text from the final topic.
    pub asset_name: String,
}
impl<T> Deref for Sac<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.data
    }
}
/// Inspect the final asset topic of a raw SAC event without decoding its payload.
pub fn sac_asset_name(event: &dyn EventData) -> Result<String> {
    match event.scval_topics().last().map(values::parse_scval) {
        Some(Parsed::Text(name)) => Ok(name),
        _ => Err(EVT_008.failure()),
    }
}
fn sac_schema(base: EventSchema) -> EventSchema {
    let mut schema = base.topic(SchemaField::new("asset", ScValType::String));
    if matches!(schema.name.as_str(), "mint" | "transfer") {
        schema.value.alternate_types.push(ScValType::Map)
    }
    schema
}
impl<T: TokenEventData> Sac<T> {
    /// Build the token schema including the mandatory final asset topic.
    pub fn schema() -> EventSchema {
        sac_schema(T::schema())
    }
    /// Encode a filter for this asset event and its optional named topic constraints.
    pub fn to_topic_filter(args: &[(&str, ScVal)]) -> Result<TopicFilter> {
        Self::schema().to_topic_filter(args)
    }
    /// Decode the standard payload and require an asset name.
    pub fn from_event(event: &dyn EventData) -> Result<Self> {
        decode(Self::schema(), event)
            .and_then(|(data, _)| sac_asset_name(event).map(|asset_name| Self { data, asset_name }))
    }
    /// Return the decoded asset event when both layout and fields match.
    pub fn try_from_event(event: &dyn EventData) -> Option<Self> {
        Self::from_event(event).ok()
    }
    /// Whether the supplied event can be decoded by this asset event type.
    pub fn is(event: &dyn EventData) -> bool {
        Self::try_from_event(event).is_some()
    }
    /// Parse the recorded asset name into its protocol representation.
    pub fn asset(&self) -> Result<Asset> {
        asset::parse_canonical(&self.asset_name)
            .map_err(|e| EVT_008.data(json!({"asset":self.asset_name})).with_cause(e))
    }
}
