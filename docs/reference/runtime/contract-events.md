# stellar_colibri::contract::events

[API reference](../README.md) · [Filter events and decode their payloads](../../guides/events.md)

Decode declared Soroban events using an immutable contract ABI. An event may conform to more than one declaration, including distinct names. Select a specific occurrence to disambiguate. The wire event remains borrowed.

## On this page

**Type alias** [`Fields`](#type-alias-fields)

**Struct** [`ContractEventBinding`](#struct-contracteventbinding) · [`ContractEventDefinition`](#struct-contracteventdefinition) · [`ContractEventOptions`](#struct-contracteventoptions) · [`ContractEventRegistry`](#struct-contracteventregistry) · [`DecodedEvent`](#struct-decodedevent) · [`NativeEventFields`](#struct-nativeeventfields)

**Trait** [`DeclaredEvent`](#trait-declaredevent) · [`EventDecoder`](#trait-eventdecoder) · [`EventSource`](#trait-eventsource)

**Function** [`contract_event_bindings`](#function-contract_event_bindings) · [`validate_event_value`](#function-validate_event_value)

## Function contract_event_bindings

Assign stable keys to every declaration in source order, including repeated names.

`pub fn contract_event_bindings(spec: &Spec) -> Vec<ContractEventBinding>` · [Source](../../../stellar-colibri/src/contract/events/registry.rs#L55)

## Struct ContractEventBinding

Collision-free key and original identity for a declared event.

`pub struct ContractEventBinding` · [Source](../../../stellar-colibri/src/contract/events/registry.rs#L5)

| Public field | Behavior |
| --- | --- |
| [`name: String`](../../../stellar-colibri/src/contract/events/registry.rs#L7) | Original name from the contract spec. |
| [`occurrence: usize`](../../../stellar-colibri/src/contract/events/registry.rs#L9) | Zero-based declaration index among events with the same name. |
| [`key: String`](../../../stellar-colibri/src/contract/events/registry.rs#L11) | Unique lookup identifier after sanitization and collision resolution. |

## Struct ContractEventDefinition

Compiled declaration with prefix, topic and data validation for one event.

`pub struct ContractEventDefinition` · [Source](../../../stellar-colibri/src/contract/events/definition.rs#L10)

| Method | Behavior |
| --- | --- |
| [`pub fn new(spec: &Spec, declaration: &ScSpecEventV0, options: ContractEventOptions) -> Result<Self>`](../../../stellar-colibri/src/contract/events/definition.rs#L20) | Compile a standalone declaration using the enclosing spec’s type definitions. |
| [`pub fn name(&self) -> &str`](../../../stellar-colibri/src/contract/events/definition.rs#L81) | Original ABI declaration name. |
| [`pub fn occurrence(&self) -> usize`](../../../stellar-colibri/src/contract/events/definition.rs#L85) | Zero-based occurrence of this name in the registry. |
| [`pub fn binding(&self) -> &ContractEventBinding`](../../../stellar-colibri/src/contract/events/definition.rs#L89) | Original name and unique registry key for this declaration. |
| [`pub fn is(&self, event: &dyn EventSource) -> bool`](../../../stellar-colibri/src/contract/events/definition.rs#L93) | Check the emitter, topics and data against the complete declaration. |
| [`pub fn from_event<'a, E: EventSource>(&self, event: &'a E) -> Result<DecodedEvent<'a, E>>`](../../../stellar-colibri/src/contract/events/definition.rs#L104) | Require an event that matches this declaration and return its decoded fields. |
| [`pub fn try_from_event<'a, E: EventSource>(&self, event: &'a E) -> Result<Option<DecodedEvent<'a, E>>>`](../../../stellar-colibri/src/contract/events/definition.rs#L108) | Return `None` on a declaration mismatch and propagate other failures. |
| [`pub fn native_fields<'a>(&self, event: &'a dyn EventSource) -> Result<NativeEventFields<'a>>`](../../../stellar-colibri/src/contract/events/definition.rs#L232) | Validate the input and borrow the exact protocol values without an intermediate JSON representation. |
| [`pub fn to_topic_filter(&self, values: &Value) -> Result<TopicFilter>`](../../../stellar-colibri/src/contract/events/filter.rs#L30) | Encode named topic values using the spec, leaving omitted topics as wildcards. |
| [`pub fn to_topic_filter_raw(&self, values: &[(&str, ScVal)]) -> Result<TopicFilter>`](../../../stellar-colibri/src/contract/events/filter.rs#L44) | Check positional XDR types by topic name and construct a filter pattern. |
| [`pub fn to_topic_filter_bound(&self, values: &[(&str, BoundValue)]) -> Result<TopicFilter>`](../../../stellar-colibri/src/contract/events/filter.rs#L51) | Require matching ABI identities for schema-bound topic values. |
| [`pub fn to_event_filter(&self, values: &Value) -> Result<EventFilter>`](../../../stellar-colibri/src/contract/events/filter.rs#L70) | Include the declaration’s contract ID restriction and encoded named topics in an RPC filter. |
| [`pub fn to_event_filter_raw(&self, values: &[(&str, ScVal)]) -> Result<EventFilter>`](../../../stellar-colibri/src/contract/events/filter.rs#L75) | Build the corresponding contract filter from named native Soroban values. |

**Conversions and other implementations**

- [`impl EventDecoder for ContractEventDefinition`](../../../stellar-colibri/src/contract/events/definition.rs#L249)

## Struct ContractEventOptions

Controls for binding and decoding spec-declared events.

`pub struct ContractEventOptions` · [Source](../../../stellar-colibri/src/contract/events/mod.rs#L25)

[Default implementation](../../../stellar-colibri/src/contract/events/mod.rs#L24).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`contract_id: Option<ContractId>`](../../../stellar-colibri/src/contract/events/mod.rs#L27) | `None` | Restrict matching and generated filters to one emitting contract. |
| [`data_fields: StructFields`](../../../stellar-colibri/src/contract/events/mod.rs#L29) | `StructFields::default()` | Field evolution policy for the event’s top-level data. |
| [`struct_fields: StructFields`](../../../stellar-colibri/src/contract/events/mod.rs#L31) | `StructFields::default()` | Field evolution policy for nested user-defined structures. |

## Struct ContractEventRegistry

Validated event declarations compiled from a single contract spec.

`pub struct ContractEventRegistry` · [Source](../../../stellar-colibri/src/contract/events/registry.rs#L82)

| Method | Behavior |
| --- | --- |
| [`pub fn decode_as<T: DeclaredEvent>(&self, event: &dyn EventSource) -> Result<T>`](../../../stellar-colibri/src/contract/events/definition.rs#L239) | Decode a matching event directly into a generated type. |
| [`pub fn try_decode_as<T: DeclaredEvent>(&self, event: &dyn EventSource) -> Result<Option<T>>`](../../../stellar-colibri/src/contract/events/definition.rs#L245) | Decode the generated type only when its declaration matches. |
| [`pub fn new(spec: &Spec, options: ContractEventOptions) -> Result<Self>`](../../../stellar-colibri/src/contract/events/registry.rs#L88) | Compile declarations and their field codecs using the chosen matching policies. |
| [`pub fn from_wasm(wasm: &[u8], options: ContractEventOptions) -> Result<Self>`](../../../stellar-colibri/src/contract/events/registry.rs#L102) | Extract an embedded spec from Wasm and compile its declared events. |
| [`pub fn contract_id(&self) -> Option<&ContractId>`](../../../stellar-colibri/src/contract/events/registry.rs#L106) | Borrow the optional emitter restriction. |
| [`pub fn list(&self) -> &[ContractEventDefinition]`](../../../stellar-colibri/src/contract/events/registry.rs#L110) | Inspect definitions in ABI declaration order. |
| [`pub fn bindings(&self) -> impl Iterator<Item = &ContractEventBinding>`](../../../stellar-colibri/src/contract/events/registry.rs#L114) | Iterate the original names and generated binding keys. |
| [`pub fn by_key(&self, key: &str) -> Option<&ContractEventDefinition>`](../../../stellar-colibri/src/contract/events/registry.rs#L118) | Find a declaration by its unique registry key. |
| [`pub fn get(&self, name: &str) -> Result<&ContractEventDefinition>`](../../../stellar-colibri/src/contract/events/registry.rs#L122) | Look up the first declaration with the given ABI name. |
| [`pub fn at(&self, name: &str, occurrence: usize) -> Result<&ContractEventDefinition>`](../../../stellar-colibri/src/contract/events/registry.rs#L126) | Look up the specified occurrence among declarations sharing an ABI name. |
| [`pub fn parse<'a, E: EventSource>(&self, event: &'a E) -> Result<Option<DecodedEvent<'a, E>>>`](../../../stellar-colibri/src/contract/events/registry.rs#L133) | Never guess between two valid declarations, even when one is stricter. |

## Trait DeclaredEvent

Associate a generated event type with its exact declaration.

`pub trait DeclaredEvent: Sized` · [Source](../../../stellar-colibri/src/contract/events/definition.rs#L212)

| Associated item | Behavior |
| --- | --- |
| [`const NAME: &'static str`](../../../stellar-colibri/src/contract/events/definition.rs#L214) | Original event symbol. |
| [`const OCCURRENCE: usize = 0`](../../../stellar-colibri/src/contract/events/definition.rs#L216) | Zero-based occurrence within declarations of this name. |

| Method | Behavior |
| --- | --- |
| [`fn from_fields(fields: &NativeEventFields<'_>) -> Result<Self>`](../../../stellar-colibri/src/contract/events/definition.rs#L218) | Construct the native event from borrowed, validated Soroban fields. |

## Struct DecodedEvent

Original event, uniquely resolved declaration and decoded named fields.

`pub struct DecodedEvent<'a, E = Event>` · [Source](../../../stellar-colibri/src/contract/events/mod.rs#L94)

| Public field | Behavior |
| --- | --- |
| [`event: &'a E`](../../../stellar-colibri/src/contract/events/mod.rs#L96) | Borrowed input retaining ledger and transaction information. |
| [`binding: ContractEventBinding`](../../../stellar-colibri/src/contract/events/mod.rs#L98) | Exact declaration selected by the decoder. |
| [`fields: Fields`](../../../stellar-colibri/src/contract/events/mod.rs#L100) | Named values from both topics and event data. |

| Method | Behavior |
| --- | --- |
| [`pub fn get(&self, key: &str) -> Option<&Value>`](../../../stellar-colibri/src/contract/events/mod.rs#L104) | Borrow a decoded value by its original field name. |

**Conversions and other implementations**

- [`impl<E> Deref for DecodedEvent<'_, E>`](../../../stellar-colibri/src/contract/events/mod.rs#L108)

## Trait EventDecoder

A custom decoder can report a mismatch with `CEV_003`. Other failures propagate unchanged, including through optional decoding.

`pub trait EventDecoder` · [Source](../../../stellar-colibri/src/contract/events/mod.rs#L76)

| Method | Behavior |
| --- | --- |
| [`fn decode(&self, event: &dyn EventSource) -> Result<Fields>`](../../../stellar-colibri/src/contract/events/mod.rs#L78) | Decode a matching event or report a typed mismatch. |
| [`fn try_decode(&self, event: &dyn EventSource) -> Result<Option<Fields>>`](../../../stellar-colibri/src/contract/events/mod.rs#L80) | Convert only `CEV_003` mismatches to `None`, preserving operational errors. |

**Available implementations**

- [`impl EventDecoder for ContractEventDefinition`](../../../stellar-colibri/src/contract/events/definition.rs#L249)

## Trait EventSource

Common access to the emitter and kind of a protocol or RPC event.

`pub trait EventSource: EventData` · [Source](../../../stellar-colibri/src/contract/events/mod.rs#L49)

| Method | Behavior |
| --- | --- |
| [`fn is_contract_event(&self) -> bool`](../../../stellar-colibri/src/contract/events/mod.rs#L51) | Whether this event was classified as a contract event. |
| [`fn contract_id(&self) -> Option<&ContractId>`](../../../stellar-colibri/src/contract/events/mod.rs#L53) | Borrow the emitter address if present. |

**Available implementations**

- [`impl EventSource for ContractEvent`](../../../stellar-colibri/src/contract/events/mod.rs#L63)
- [`impl EventSource for Event`](../../../stellar-colibri/src/contract/events/mod.rs#L55)

## Type alias Fields

Topic and data fields keyed by their original ABI names.

`pub type Fields = Map<String, Value>;` · [Source](../../../stellar-colibri/src/contract/events/mod.rs#L73)

## Struct NativeEventFields

Validated, borrowed fields for native generated event types. This preserves integer widths, symbol/string tags, and arbitrary `ScVal` data.

`pub struct NativeEventFields<'a>(/* private fields */);` · [Source](../../../stellar-colibri/src/contract/events/definition.rs#L193)

[Default implementation](../../../stellar-colibri/src/contract/events/definition.rs#L192).

| Method | Behavior |
| --- | --- |
| `NativeEventFields<'_>` · [`pub fn get<T: SorobanValue>(&self, name: &str) -> Result<T>`](../../../stellar-colibri/src/contract/events/definition.rs#L196) | Decode a validated native field as the requested Rust type. |

## Function validate_event_value

Validate a value using the same transitive ABI checks as event fields.

`pub fn validate_event_value(spec: &Spec, raw: &ScVal, ty: &ScSpecTypeDef) -> Result<()>` · [Source](../../../stellar-colibri/src/contract/events/mod.rs#L34)
