# stellar_colibri::event

[API reference](../README.md) · [Filter events and decode their payloads](../../guides/events.md)

RPC and ledger-close events. Keep the original values for exact wire-type checks, use the parsed projection for inspection, or decode a known event schema.

## Modules

| Module | Purpose |
| --- | --- |
| [`sac`](event-sac.md) | Typed Stellar Asset Contract events including their final asset topic. |
| [`sep41`](event-sep41.md) | Typed SEP-41 events with support for application extensions. |

## On this page

**Type alias** [`EventExtensions`](#type-alias-eventextensions) · [`TopicFilter`](#type-alias-topicfilter)

**Struct** [`Approve`](#struct-approve) · [`Burn`](#struct-burn) · [`Clawback`](#struct-clawback) · [`Event`](#struct-event) · [`EventFilter`](#struct-eventfilter) · [`EventId`](#struct-eventid) · [`EventResponse`](#struct-eventresponse) · [`EventSchema`](#struct-eventschema) · [`EventTemplate`](#struct-eventtemplate) · [`Mint`](#struct-mint) · [`ParsedEvent`](#struct-parsedevent) · [`Sac`](#struct-sac) · [`SchemaField`](#struct-schemafield) · [`Sep41`](#struct-sep41) · [`SetAdmin`](#struct-setadmin) · [`SetAuthorized`](#struct-setauthorized) · [`Transfer`](#struct-transfer)

**Enum** [`EventMuxedId`](#enum-eventmuxedid) · [`EventType`](#enum-eventtype) · [`Segment`](#enum-segment)

**Trait** [`AddressKind`](#trait-addresskind) · [`EventData`](#trait-eventdata) · [`Sep41EventData`](#trait-sep41eventdata) · [`TokenEventData`](#trait-tokeneventdata)

**Function** [`decode_event_ledger`](#function-decode_event_ledger) · [`is_event_id`](#function-is_event_id) · [`is_event_muxed_data`](#function-is_event_muxed_data) · [`is_included_in_filters`](#function-is_included_in_filters) · [`is_ledger_close_meta_v1`](#function-is_ledger_close_meta_v1) · [`is_ledger_close_meta_v2`](#function-is_ledger_close_meta_v2) · [`ledger_events`](#function-ledger_events) · [`parse_events`](#function-parse_events) · [`parse_events_from_ledger_close_meta`](#function-parse_events_from_ledger_close_meta) · [`sac_asset_name`](#function-sac_asset_name) · [`topics_match`](#function-topics_match) · [`validate_rpc_topic_filter`](#function-validate_rpc_topic_filter)

## Trait AddressKind

These helpers apply to all parties, including spenders and administrators.

`pub trait AddressKind` · [Source](../../../stellar-colibri/src/event/standards.rs#L78)

| Method | Behavior |
| --- | --- |
| [`fn is_account(&self) -> bool`](../../../stellar-colibri/src/event/standards.rs#L80) | Whether this party is an ordinary Stellar account. |
| [`fn is_contract(&self) -> bool`](../../../stellar-colibri/src/event/standards.rs#L82) | Whether this party is a contract. |

**Available implementations**

- [`impl AddressKind for ScAddress`](../../../stellar-colibri/src/event/standards.rs#L84)

## Struct Approve

A spending allowance granted by a token owner.

`pub struct Approve` · [Source](../../../stellar-colibri/src/event/standards.rs#L262)

| Public field | Behavior |
| --- | --- |
| [`from: ScAddress`](../../../stellar-colibri/src/event/standards.rs#L264) | Owner granting the allowance. |
| [`spender: ScAddress`](../../../stellar-colibri/src/event/standards.rs#L266) | Address permitted to spend on the owner’s behalf. |
| [`amount: i128`](../../../stellar-colibri/src/event/standards.rs#L268) | Allowed integer amount. |
| [`live_until_ledger: u32`](../../../stellar-colibri/src/event/standards.rs#L270) | Last ledger for which the allowance applies. |

**Conversions and other implementations**

- [`impl Sep41EventData for Approve`](../../../stellar-colibri/src/event/standards.rs#L291)
- [`impl TokenEventData for Approve`](../../../stellar-colibri/src/event/standards.rs#L272)

## Struct Burn

Destruction of existing token units.

`pub struct Burn` · [Source](../../../stellar-colibri/src/event/standards.rs#L218)

| Public field | Behavior |
| --- | --- |
| [`from: ScAddress`](../../../stellar-colibri/src/event/standards.rs#L220) | Debited owner. |
| [`amount: i128`](../../../stellar-colibri/src/event/standards.rs#L222) | Number of units destroyed. |

**Conversions and other implementations**

- [`impl Sep41EventData for Burn`](../../../stellar-colibri/src/event/standards.rs#L238)
- [`impl TokenEventData for Burn`](../../../stellar-colibri/src/event/standards.rs#L224)

## Struct Clawback

Administrative reclamation of a holder’s units.

`pub struct Clawback` · [Source](../../../stellar-colibri/src/event/standards.rs#L243)

| Public field | Behavior |
| --- | --- |
| [`from: ScAddress`](../../../stellar-colibri/src/event/standards.rs#L245) | Holder from whom the units were reclaimed. |
| [`amount: i128`](../../../stellar-colibri/src/event/standards.rs#L247) | Number of units reclaimed. |

**Conversions and other implementations**

- [`impl Sep41EventData for Clawback`](../../../stellar-colibri/src/event/standards.rs#L257)
- [`impl TokenEventData for Clawback`](../../../stellar-colibri/src/event/standards.rs#L249)

## Function decode_event_ledger

Preserve unsupported-version diagnostics before passing bytes to the generated decoder.

`pub fn decode_event_ledger(bytes: &[u8]) -> Result<LedgerCloseMeta>` · [Source](../../../stellar-colibri/src/event/ledger.rs#L13)

## Struct Event

Decoded event retaining the original RPC location and precise XDR types.

`pub struct Event` · [Source](../../../stellar-colibri/src/event/mod.rs#L78)

| Public field | Behavior |
| --- | --- |
| [`id: EventId`](../../../stellar-colibri/src/event/mod.rs#L80) | Typed cursor containing historical operation and event coordinates. |
| [`event_type: EventType`](../../../stellar-colibri/src/event/mod.rs#L82) | Contract or system classification. |
| [`ledger: u32`](../../../stellar-colibri/src/event/mod.rs#L84) | Ledger in which the event was emitted. |
| [`ledger_closed_at: String`](../../../stellar-colibri/src/event/mod.rs#L86) | Close time preserved in the event source’s representation. |
| [`transaction_index: u32`](../../../stellar-colibri/src/event/mod.rs#L88) | Transaction position in the ledger. |
| [`operation_index: u32`](../../../stellar-colibri/src/event/mod.rs#L90) | Operation position within the transaction. |
| [`in_successful_contract_call: Option<bool>`](../../../stellar-colibri/src/event/mod.rs#L92) | Some RPC deployments omit this field. Absence is not a failed call. |
| [`tx_hash: String`](../../../stellar-colibri/src/event/mod.rs#L94) | Hash of the transaction that emitted the event. |
| [`contract_id: Option<ContractId>`](../../../stellar-colibri/src/event/mod.rs#L96) | Contract responsible for the event, when available. |
| [`scval_topics: Vec<ScVal>`](../../../stellar-colibri/src/event/mod.rs#L98) | Ordered topics retaining symbol, string and integer discriminants. |
| [`scval_value: ScVal`](../../../stellar-colibri/src/event/mod.rs#L100) | Raw event data value. |

| Method | Behavior |
| --- | --- |
| [`pub fn from_event_response(raw: EventResponse) -> Result<Self>`](../../../stellar-colibri/src/event/mod.rs#L104) | Validate the cursor and emitter and decode each Soroban value. |
| [`pub fn from_json(value: Value) -> Result<Self>`](../../../stellar-colibri/src/event/mod.rs#L139) | Parse a JSON object returned by `getEvents`. |
| [`pub fn topics(&self) -> Vec<Parsed>`](../../../stellar-colibri/src/event/mod.rs#L143) | Project all topics to convenient dynamic values. |
| [`pub fn value(&self) -> Parsed`](../../../stellar-colibri/src/event/mod.rs#L147) | Project the payload to a dynamic value. |
| [`pub fn matches(&self, filters: &[EventFilter]) -> Result<bool>`](../../../stellar-colibri/src/event/mod.rs#L151) | Apply the same alternative filters used for RPC queries to this local event. |

**Conversions and other implementations**

- [`impl EventData for Event`](../../../stellar-colibri/src/event/mod.rs#L169)
- [`impl EventSource for Event`](../../../stellar-colibri/src/contract/events/mod.rs#L55)

## Trait EventData

A schema can decode RPC events, operation events and diagnostic payloads without copying the original data or making up an RPC cursor.

`pub trait EventData` · [Source](../../../stellar-colibri/src/event/mod.rs#L163)

| Method | Behavior |
| --- | --- |
| [`fn scval_topics(&self) -> &[ScVal]`](../../../stellar-colibri/src/event/mod.rs#L165) | Borrow the event topics without converting them. |
| [`fn scval_value(&self) -> &ScVal`](../../../stellar-colibri/src/event/mod.rs#L167) | Borrow the original data value. |

**Available implementations**

- [`impl EventData for ContractEvent`](../../../stellar-colibri/src/event/mod.rs#L177)
- [`impl EventData for Event`](../../../stellar-colibri/src/event/mod.rs#L169)

## Type alias EventExtensions

Application-specific map entries retaining their original Soroban values.

`pub type EventExtensions = BTreeMap<String, ScVal>;` · [Source](../../../stellar-colibri/src/event/standards.rs#L93)

## Struct EventFilter

RPC and local filter. Distinct criteria are combined and alternatives within each list are allowed.

`pub struct EventFilter` · [Source](../../../stellar-colibri/src/event/filter.rs#L93)

[Default implementation](../../../stellar-colibri/src/event/filter.rs#L92).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`event_type: Option<EventType>`](../../../stellar-colibri/src/event/filter.rs#L95) | `None` | Optional restriction to system or contract events. |
| [`contract_ids: Vec<ContractId>`](../../../stellar-colibri/src/event/filter.rs#L97) | `Vec::new()` | Accepted emitters, empty to accept any. |
| [`topics: Vec<TopicFilter>`](../../../stellar-colibri/src/event/filter.rs#L99) | `Vec::new()` | Alternative topic patterns, empty for no topic restriction. |

| Method | Behavior |
| --- | --- |
| [`pub fn new() -> Self`](../../../stellar-colibri/src/event/filter.rs#L103) | Create an unrestricted event filter. |
| [`pub fn of_type(self, kind: EventType) -> Self`](../../../stellar-colibri/src/event/filter.rs#L108) | Limit the filter to one event kind. |
| [`pub fn contract(self, id: ContractId) -> Self`](../../../stellar-colibri/src/event/filter.rs#L114) | Add an accepted emitter. |
| [`pub fn topic(self, pattern: TopicFilter) -> Self`](../../../stellar-colibri/src/event/filter.rs#L120) | Append an alternative topic pattern. |
| [`pub fn to_raw_event_filter(&self) -> Result<Value>`](../../../stellar-colibri/src/event/filter.rs#L125) | Check RPC limits and encode the filter as request JSON with base64 XDR topics. |
| [`pub fn matches_type(&self, kind: EventType) -> bool`](../../../stellar-colibri/src/event/filter.rs#L148) | Test the optional event kind restriction. |
| [`pub fn matches_contract_id(&self, id: &ContractId) -> bool`](../../../stellar-colibri/src/event/filter.rs#L152) | Check whether the specified contract is accepted. |
| [`pub fn matches_topics(&self, topics: &[ScVal]) -> Result<bool>`](../../../stellar-colibri/src/event/filter.rs#L156) | Accept a matching pattern or an unrestricted topic list. |

## Struct EventId

A historical TOID and a zero-based event index, ordered as on the wire.

`pub struct EventId` · [Source](../../../stellar-colibri/src/event/id.rs#L6)

| Method | Behavior |
| --- | --- |
| [`pub fn new(toid: Toid, event_number: i64) -> Result<Self>`](../../../stellar-colibri/src/event/id.rs#L12) | The constructor takes the one-based ordinal. RPC encodes the suffix starting at zero. |
| [`pub fn from_parts(ledger_sequence: u32, transaction_order: u32, operation_index: u32, event_number: i64) -> Result<Self>`](../../../stellar-colibri/src/event/id.rs#L22) | Encode a ledger sequence and one-based transaction, operation and event ordinals. |
| [`pub const fn toid(self) -> Toid`](../../../stellar-colibri/src/event/id.rs#L32) | Return the historical operation identifier without its event suffix. |
| [`pub fn position(self) -> Position`](../../../stellar-colibri/src/event/id.rs#L36) | Recover the operation’s ledger and transaction coordinates. |
| [`pub const fn event_index(self) -> u64`](../../../stellar-colibri/src/event/id.rs#L40) | The zero-based number used in the RPC cursor. Parsing accepts all ten-digit suffixes. |

| Trait implementation | Behavior |
| --- | --- |
| `Ord` · [`fn cmp(&self, other: &EventId) -> Ordering`](../../../stellar-colibri/src/event/id.rs#L5) | Compare two values using their total ordering. |
| `Display` · [`fn fmt(&self, f: &mut Formatter<'_>) -> Result`](../../../stellar-colibri/src/event/id.rs#L45) | Format the value with the standard Rust display formatter. |
| `FromStr` · [`fn from_str(text: &str) -> Result<Self>`](../../../stellar-colibri/src/event/id.rs#L51) | Parse text using `str::parse` and handle the associated error. |
| `Serialize` · [`fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error>`](../../../stellar-colibri/src/event/id.rs#L65) | Write the value through a Serde serializer. |

## Enum EventMuxedId

Events with a map amount can carry an optional CAP-67 destination identifier.

`pub enum EventMuxedId` · [Source](../../../stellar-colibri/src/event/standards.rs#L44)

| Variant and payload | Behavior |
| --- | --- |
| [`Id(u64)`](../../../stellar-colibri/src/event/standards.rs#L46) | A 64-bit destination identifier. |
| [`Text(String)`](../../../stellar-colibri/src/event/standards.rs#L48) | A UTF-8 text identifier. |
| [`Hash([u8; 32])`](../../../stellar-colibri/src/event/standards.rs#L50) | A 32-byte hash identifier. |

## Struct EventResponse

The `getEvents` response before decoding the XDR fields.

`pub struct EventResponse` · [Source](../../../stellar-colibri/src/event/mod.rs#L50)

| Public field | Behavior |
| --- | --- |
| [`id: String`](../../../stellar-colibri/src/event/mod.rs#L52) | Textual event cursor from RPC. |
| [`event_type: String`](../../../stellar-colibri/src/event/mod.rs#L55) | Server’s event classification. |
| [`ledger: u32`](../../../stellar-colibri/src/event/mod.rs#L57) | Ledger containing this event. |
| [`ledger_closed_at: String`](../../../stellar-colibri/src/event/mod.rs#L59) | Server’s close-time representation. |
| [`transaction_index: u32`](../../../stellar-colibri/src/event/mod.rs#L61) | Transaction position supplied by the server. |
| [`operation_index: u32`](../../../stellar-colibri/src/event/mod.rs#L63) | Operation position supplied by the server. |
| [`in_successful_contract_call: Option<bool>`](../../../stellar-colibri/src/event/mod.rs#L65) | Some RPC deployments omit this field. Absence is not a failed call. |
| [`tx_hash: String`](../../../stellar-colibri/src/event/mod.rs#L67) | Transaction hash reported for this event. |
| [`contract_id: Option<String>`](../../../stellar-colibri/src/event/mod.rs#L69) | Optional encoded C address. |
| [`topic: Vec<String>`](../../../stellar-colibri/src/event/mod.rs#L72) | Topics encoded as individual base64 Soroban values. |
| [`value: String`](../../../stellar-colibri/src/event/mod.rs#L74) | Base64 XDR event data. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/event/mod.rs#L48) | Write the value through a Serde serializer. |

## Struct EventSchema

Runtime event schema with ordered topics, a leading name and a data projection.

`pub struct EventSchema` · [Source](../../../stellar-colibri/src/event/template.rs#L94)

| Public field | Behavior |
| --- | --- |
| [`name: String`](../../../stellar-colibri/src/event/template.rs#L96) | Required first topic identifying the event. |
| [`topics: Vec<SchemaField>`](../../../stellar-colibri/src/event/template.rs#L98) | Topic fields after the event name, in declaration order. |
| [`value: SchemaField`](../../../stellar-colibri/src/event/template.rs#L100) | Named projection of the event data. |
| [`wire_types: bool`](../../../stellar-colibri/src/event/template.rs#L104) | Require exact XDR discriminants for fields. |
| [`prefix: bool`](../../../stellar-colibri/src/event/template.rs#L102) | Allow additional trailing topics. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(name: impl Into<String>, value: SchemaField) -> Self`](../../../stellar-colibri/src/event/template.rs#L108) | Start a schema with a leading event name and a single value projection. |
| [`pub fn topic(self, field: SchemaField) -> Self`](../../../stellar-colibri/src/event/template.rs#L119) | Append a field after the previous topic. |
| [`pub fn prefix(self) -> Self`](../../../stellar-colibri/src/event/template.rs#L125) | Accept additional trailing topics. RPC filters end with `**`. |
| [`pub fn strict(self) -> Self`](../../../stellar-colibri/src/event/template.rs#L131) | Check exact XDR arms and restrict address fields to accounts and contracts. |
| [`pub fn is(&self, event: &dyn EventData) -> bool`](../../../stellar-colibri/src/event/template.rs#L142) | Check the name, topic count, field types and data shape. |
| [`pub fn from_event<'a>(&'a self, event: &'a Event) -> Result<EventTemplate<'a>>`](../../../stellar-colibri/src/event/template.rs#L161) | Require a matching borrowed event and expose its named fields. |
| [`pub fn try_from_event<'a>(&'a self, event: &'a Event) -> Option<EventTemplate<'a>>`](../../../stellar-colibri/src/event/template.rs#L165) | Borrow a matching event or return `None`. |
| [`pub fn from_event_response(&self, response: EventResponse) -> Result<EventTemplate<'_>>`](../../../stellar-colibri/src/event/template.rs#L172) | Decode an RPC response and retain the resulting event in the projection. |
| [`pub fn try_from_event_response(&self, response: EventResponse) -> Result<Option<EventTemplate<'_>>>`](../../../stellar-colibri/src/event/template.rs#L177) | Attempt to decode a matching projection from an RPC response. |
| [`pub fn to_topic_filter(&self, args: &[(&str, ScVal)]) -> Result<TopicFilter>`](../../../stellar-colibri/src/event/template.rs#L188) | Encode constraints on named topics and fill unbound positions with wildcards. |

## Struct EventTemplate

Borrows a verified event, or owns the event when decoded from a response.

`pub struct EventTemplate<'a>` · [Source](../../../stellar-colibri/src/event/template.rs#L202)

| Method | Behavior |
| --- | --- |
| `EventTemplate<'_>` · [`pub fn get_raw(&self, field: &str) -> Result<&ScVal>`](../../../stellar-colibri/src/event/template.rs#L214) | Borrow the original topic or data value by field name. |
| `EventTemplate<'_>` · [`pub fn get(&self, field: &str) -> Result<Parsed>`](../../../stellar-colibri/src/event/template.rs#L226) | Project the named field to a dynamic value. |
| `EventTemplate<'_>` · [`pub fn get_as<T: values::SorobanValue>(&self, field: &str) -> Result<T>`](../../../stellar-colibri/src/event/template.rs#L230) | Decode the named field using its requested native representation. |

**Conversions and other implementations**

- [`impl Deref for EventTemplate<'_>`](../../../stellar-colibri/src/event/template.rs#L206)

## Enum EventType

Kind of event exposed by the RPC event reader.

`pub enum EventType` · [Source](../../../stellar-colibri/src/event/mod.rs#L20)

| Variant and payload | Behavior |
| --- | --- |
| [`Contract`](../../../stellar-colibri/src/event/mod.rs#L22) | Contract-defined event. |
| [`System`](../../../stellar-colibri/src/event/mod.rs#L24) | Host or protocol event. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/event/mod.rs#L18) | Write the value through a Serde serializer. |
| `FromStr` · [`fn from_str(name: &str) -> Result<Self>`](../../../stellar-colibri/src/event/mod.rs#L28) | Parse text using `str::parse` and handle the associated error. |

**Conversions and other implementations**

- [`impl TryFrom<ContractEventType> for EventType`](../../../stellar-colibri/src/event/mod.rs#L36)

## Function is_event_id

Validate a complete RPC event cursor.

`pub fn is_event_id(id: &str) -> bool` · [Source](../../../stellar-colibri/src/event/id.rs#L77)

## Function is_event_muxed_data

Detect a data map containing an integer amount. Full decoding also validates the destination identifier.

`pub fn is_event_muxed_data(value: &ScVal) -> bool` · [Source](../../../stellar-colibri/src/event/standards.rs#L68)

## Function is_included_in_filters

Within one filter all specified conditions must hold. Filters are alternatives. As in the TypeScript ledger parser, unavailable fields skip their condition.

`pub fn is_included_in_filters(filters: &[EventFilter], kind: Option<EventType>, id: Option<&ContractId>, topics: Option<&[ScVal]>) -> Result<bool>` · [Source](../../../stellar-colibri/src/event/filter.rs#L167)

## Function is_ledger_close_meta_v1

Identify version-one close metadata without decoding its events.

`pub fn is_ledger_close_meta_v1(meta: &LedgerCloseMeta) -> bool` · [Source](../../../stellar-colibri/src/event/ledger.rs#L5)

## Function is_ledger_close_meta_v2

Identify version-two close metadata without decoding its events.

`pub fn is_ledger_close_meta_v2(meta: &LedgerCloseMeta) -> bool` · [Source](../../../stellar-colibri/src/event/ledger.rs#L9)

## Function ledger_events

Lazily walk operation events in application order, retaining original ordinals when earlier events are filtered out. Transaction-level fees are separate.

`pub fn ledger_events<'a>(meta: &'a LedgerCloseMeta, filters: &'a [EventFilter]) -> Result<impl Iterator<Item = Result<Event>> + 'a>` · [Source](../../../stellar-colibri/src/event/ledger.rs#L119)

## Struct Mint

Issuance of new units to a recipient.

`pub struct Mint` · [Source](../../../stellar-colibri/src/event/standards.rs#L190)

| Public field | Behavior |
| --- | --- |
| [`to: ScAddress`](../../../stellar-colibri/src/event/standards.rs#L192) | Credited address. |
| [`amount: i128`](../../../stellar-colibri/src/event/standards.rs#L194) | Number of units issued. |
| [`to_muxed_id: Option<EventMuxedId>`](../../../stellar-colibri/src/event/standards.rs#L196) | Optional recipient identifier from the event data. |

**Conversions and other implementations**

- [`impl Sep41EventData for Mint`](../../../stellar-colibri/src/event/standards.rs#L213)
- [`impl TokenEventData for Mint`](../../../stellar-colibri/src/event/standards.rs#L198)

## Function parse_events

Project an optional event list while preserving the distinction between missing and empty.

`pub fn parse_events<'a, T>(events: Option<&'a [T]>) -> Option<Vec<ParsedEvent>> where ParsedEvent: From<&'a T>,` · [Source](../../../stellar-colibri/src/event/mod.rs#L222)

## Function parse_events_from_ledger_close_meta

Each callback finishes before the next event is decoded.

`pub async fn parse_events_from_ledger_close_meta<F, Fut>(meta: &LedgerCloseMeta, filters: &[EventFilter], on_event: F) -> Result<()> where F: FnMut(Event) -> Fut, Fut: Future<Output = Result<()>>,` · [Source](../../../stellar-colibri/src/event/ledger.rs#L137)

## Struct ParsedEvent

Dynamic event fields shared by protocol events and host diagnostics.

`pub struct ParsedEvent` · [Source](../../../stellar-colibri/src/event/mod.rs#L189)

| Public field | Behavior |
| --- | --- |
| [`event_type: ContractEventType`](../../../stellar-colibri/src/event/mod.rs#L191) | Full protocol event type, including diagnostic events. |
| [`contract_id: Option<ContractId>`](../../../stellar-colibri/src/event/mod.rs#L193) | Emitting contract if identified. |
| [`topics: Vec<Parsed>`](../../../stellar-colibri/src/event/mod.rs#L195) | Decoded topics. |
| [`data: Parsed`](../../../stellar-colibri/src/event/mod.rs#L197) | Decoded event data. |
| [`in_successful_contract_call: Option<bool>`](../../../stellar-colibri/src/event/mod.rs#L199) | Host success indicator, present when the source is a diagnostic event. |

**Conversions and other implementations**

- [`impl From<&ContractEvent> for ParsedEvent`](../../../stellar-colibri/src/event/mod.rs#L201)
- [`impl From<&DiagnosticEvent> for ParsedEvent`](../../../stellar-colibri/src/event/mod.rs#L212)

## Struct Sac

Stellar Asset Contract event retaining the asset name supplied by the emitter.

`pub struct Sac<T>` · [Source](../../../stellar-colibri/src/event/standards.rs#L406)

| Public field | Behavior |
| --- | --- |
| [`data: T`](../../../stellar-colibri/src/event/standards.rs#L408) | Typed event payload. |
| [`asset_name: String`](../../../stellar-colibri/src/event/standards.rs#L410) | Asset text from the final topic. |

| Method | Behavior |
| --- | --- |
| [`pub fn schema() -> EventSchema`](../../../stellar-colibri/src/event/standards.rs#L434) | Build the token schema including the mandatory final asset topic. |
| [`pub fn to_topic_filter(args: &[(&str, ScVal)]) -> Result<TopicFilter>`](../../../stellar-colibri/src/event/standards.rs#L438) | Encode a filter for this asset event and its optional named topic constraints. |
| [`pub fn from_event(event: &dyn EventData) -> Result<Self>`](../../../stellar-colibri/src/event/standards.rs#L442) | Decode the standard payload and require an asset name. |
| [`pub fn try_from_event(event: &dyn EventData) -> Option<Self>`](../../../stellar-colibri/src/event/standards.rs#L447) | Return the decoded asset event when both layout and fields match. |
| [`pub fn is(event: &dyn EventData) -> bool`](../../../stellar-colibri/src/event/standards.rs#L451) | Whether the supplied event can be decoded by this asset event type. |
| [`pub fn asset(&self) -> Result<Asset>`](../../../stellar-colibri/src/event/standards.rs#L455) | Parse the recorded asset name into its protocol representation. |

**Conversions and other implementations**

- [`impl<T> Deref for Sac<T>`](../../../stellar-colibri/src/event/standards.rs#L412)

## Function sac_asset_name

Inspect the final asset topic of a raw SAC event without decoding its payload.

`pub fn sac_asset_name(event: &dyn EventData) -> Result<String>` · [Source](../../../stellar-colibri/src/event/standards.rs#L419)

## Struct SchemaField

An event accessor can accept more wire types than its primary filter type.

`pub struct SchemaField` · [Source](../../../stellar-colibri/src/event/template.rs#L6)

| Public field | Behavior |
| --- | --- |
| [`name: String`](../../../stellar-colibri/src/event/template.rs#L8) | Name used for projection and filter arguments. |
| [`primary: Option<ScValType>`](../../../stellar-colibri/src/event/template.rs#L10) | First expected Soroban type or `None` for an unconstrained projection. |
| [`alternate_types: Vec<ScValType>`](../../../stellar-colibri/src/event/template.rs#L12) | Other accepted types for decoding. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(name: impl Into<String>, primary: ScValType) -> Self`](../../../stellar-colibri/src/event/template.rs#L16) | Define a named field with a primary type. |
| [`pub fn any(name: impl Into<String>) -> Self`](../../../stellar-colibri/src/event/template.rs#L24) | A projection with no type constraint. It cannot be used as an exact filter. |
| [`pub fn or(self, alternate: ScValType) -> Self`](../../../stellar-colibri/src/event/template.rs#L33) | Accept another type when matching this field. |

## Enum Segment

RPC topic patterns allow up to four constraints and one optional trailing `Rest`.

`pub enum Segment` · [Source](../../../stellar-colibri/src/event/filter.rs#L5)

| Variant and payload | Behavior |
| --- | --- |
| [`Exact(ScVal)`](../../../stellar-colibri/src/event/filter.rs#L7) | Require a topic equal to this Soroban value. |
| [`Any`](../../../stellar-colibri/src/event/filter.rs#L9) | Matches one value (`*`). |
| [`Rest`](../../../stellar-colibri/src/event/filter.rs#L11) | Matches zero or more values (`**`). |

| Method | Behavior |
| --- | --- |
| [`pub fn comparison_error(&self, actual: &ScVal, cause: impl Error + Send + Sync + 'static) -> ColibriError`](../../../stellar-colibri/src/event/filter.rs#L27) | Preserve both segment descriptions even when XDR conversion fails. |

**Conversions and other implementations**

- [`impl From<ScVal> for Segment`](../../../stellar-colibri/src/event/filter.rs#L13)

## Struct Sep41

SEP-41 event with typed standard fields and independently accessible extensions.

`pub struct Sep41<T>` · [Source](../../../stellar-colibri/src/event/standards.rs#L358)

| Public field | Behavior |
| --- | --- |
| [`data: T`](../../../stellar-colibri/src/event/standards.rs#L360) | Standard event payload. |

| Method | Behavior |
| --- | --- |
| [`pub fn schema() -> EventSchema`](../../../stellar-colibri/src/event/standards.rs#L371) | Build the strict prefix schema, permitting additional topics and map payloads. |
| [`pub fn to_topic_filter(args: &[(&str, ScVal)]) -> Result<TopicFilter>`](../../../stellar-colibri/src/event/standards.rs#L377) | Encode named standard topics and permit trailing extension topics. |
| [`pub fn from_event(event: &dyn EventData) -> Result<Self>`](../../../stellar-colibri/src/event/standards.rs#L381) | Decode required fields and preserve any additional values. |
| [`pub fn try_from_event(event: &dyn EventData) -> Option<Self>`](../../../stellar-colibri/src/event/standards.rs#L385) | Attempt decoding, returning `None` for a mismatch or invalid payload. |
| [`pub fn is(event: &dyn EventData) -> bool`](../../../stellar-colibri/src/event/standards.rs#L389) | Whether the full event can be decoded as this token type. |
| [`pub fn extensions(&self) -> &EventExtensions`](../../../stellar-colibri/src/event/standards.rs#L393) | The original XDR, including nonstandard values. Standard fields have been removed. |
| [`pub fn decode_extensions<U, E: Error + Send + Sync + 'static>(&self, decoder: impl FnOnce(&EventExtensions) -> Result<U, E>) -> Result<U>`](../../../stellar-colibri/src/event/standards.rs#L397) | Interpret application fields and preserve a decoder failure as a typed source. |

**Conversions and other implementations**

- [`impl<T> Deref for Sep41<T>`](../../../stellar-colibri/src/event/standards.rs#L363)

## Trait Sep41EventData

A standard token event that supports extension decoding.

`pub trait Sep41EventData: TokenEventData` · [Source](../../../stellar-colibri/src/event/standards.rs#L152)

| Associated item | Behavior |
| --- | --- |
| [`const EXTENSION_ERROR: ErrorCode`](../../../stellar-colibri/src/event/standards.rs#L154) | Event-specific error code for an application extension decoder failure. |

**Available implementations**

- [`impl Sep41EventData for Approve`](../../../stellar-colibri/src/event/standards.rs#L291)
- [`impl Sep41EventData for Burn`](../../../stellar-colibri/src/event/standards.rs#L238)
- [`impl Sep41EventData for Clawback`](../../../stellar-colibri/src/event/standards.rs#L257)
- [`impl Sep41EventData for Mint`](../../../stellar-colibri/src/event/standards.rs#L213)
- [`impl Sep41EventData for Transfer`](../../../stellar-colibri/src/event/standards.rs#L185)

## Struct SetAdmin

Change of an asset contract’s administrator.

`pub struct SetAdmin` · [Source](../../../stellar-colibri/src/event/standards.rs#L296)

| Public field | Behavior |
| --- | --- |
| [`admin: ScAddress`](../../../stellar-colibri/src/event/standards.rs#L298) | Administrator before the change. |
| [`new_admin: ScAddress`](../../../stellar-colibri/src/event/standards.rs#L300) | Administrator after the change. |

**Conversions and other implementations**

- [`impl TokenEventData for SetAdmin`](../../../stellar-colibri/src/event/standards.rs#L302)

## Struct SetAuthorized

Change of permission to use an asset.

`pub struct SetAuthorized` · [Source](../../../stellar-colibri/src/event/standards.rs#L318)

| Public field | Behavior |
| --- | --- |
| [`account: ScAddress`](../../../stellar-colibri/src/event/standards.rs#L320) | Account or contract whose permission changed. |
| [`authorize: bool`](../../../stellar-colibri/src/event/standards.rs#L322) | True when authorization was granted. |

**Conversions and other implementations**

- [`impl TokenEventData for SetAuthorized`](../../../stellar-colibri/src/event/standards.rs#L324)

## Trait TokenEventData

The same native Rust payload can appear in a SAC event with an asset topic or in a SEP-41 event with additional topics and application fields.

`pub trait TokenEventData: Sized` · [Source](../../../stellar-colibri/src/event/standards.rs#L145)

| Method | Behavior |
| --- | --- |
| [`fn schema() -> EventSchema`](../../../stellar-colibri/src/event/standards.rs#L147) | Describe the topic and data layout shared by the token and asset decoders. |
| [`fn decode(event: &dyn EventData, extensions: &mut EventExtensions) -> Option<Self>`](../../../stellar-colibri/src/event/standards.rs#L149) | Read a matching event and collect any additional payload fields. |

**Available implementations**

- [`impl TokenEventData for Approve`](../../../stellar-colibri/src/event/standards.rs#L272)
- [`impl TokenEventData for Burn`](../../../stellar-colibri/src/event/standards.rs#L224)
- [`impl TokenEventData for Clawback`](../../../stellar-colibri/src/event/standards.rs#L249)
- [`impl TokenEventData for Mint`](../../../stellar-colibri/src/event/standards.rs#L198)
- [`impl TokenEventData for SetAdmin`](../../../stellar-colibri/src/event/standards.rs#L302)
- [`impl TokenEventData for SetAuthorized`](../../../stellar-colibri/src/event/standards.rs#L324)
- [`impl TokenEventData for Transfer`](../../../stellar-colibri/src/event/standards.rs#L169)

## Type alias TopicFilter

Ordered topic constraints with an optional final rest wildcard.

`pub type TopicFilter = Vec<Segment>;` · [Source](../../../stellar-colibri/src/event/filter.rs#L51)

## Function topics_match

Match a validated pattern locally against raw topics, including single and rest wildcards.

`pub fn topics_match(pattern: &[Segment], topics: &[ScVal]) -> Result<bool>` · [Source](../../../stellar-colibri/src/event/filter.rs#L70)

## Struct Transfer

Movement of token units from one address to another.

`pub struct Transfer` · [Source](../../../stellar-colibri/src/event/standards.rs#L159)

| Public field | Behavior |
| --- | --- |
| [`from: ScAddress`](../../../stellar-colibri/src/event/standards.rs#L161) | Address debited by the transfer. |
| [`to: ScAddress`](../../../stellar-colibri/src/event/standards.rs#L163) | Address receiving the units. |
| [`amount: i128`](../../../stellar-colibri/src/event/standards.rs#L165) | Integer units transferred before decimal formatting. |
| [`to_muxed_id: Option<EventMuxedId>`](../../../stellar-colibri/src/event/standards.rs#L167) | Optional destination identifier carried in the data map. |

**Conversions and other implementations**

- [`impl Sep41EventData for Transfer`](../../../stellar-colibri/src/event/standards.rs#L185)
- [`impl TokenEventData for Transfer`](../../../stellar-colibri/src/event/standards.rs#L169)

## Function validate_rpc_topic_filter

Validate one to four topic constraints or a pattern ending with a single `**` wildcard.

`pub fn validate_rpc_topic_filter(pattern: &[Segment]) -> Result<()>` · [Source](../../../stellar-colibri/src/event/filter.rs#L57)
