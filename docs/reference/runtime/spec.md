# stellar_colibri::spec

[API reference](../README.md) · [Typed values, dynamic maps and specifications](../../guides/values.md)

Contract specifications from Wasm or XDR, checked dynamically or through generated Rust types. Reading a spec never instantiates or executes a guest.

## On this page

**Struct** [`BoundValue`](#struct-boundvalue) · [`Codec`](#struct-codec) · [`ContractError`](#struct-contracterror) · [`ContractMetadata`](#struct-contractmetadata) · [`InvalidSepClaim`](#struct-invalidsepclaim) · [`MetadataEntry`](#struct-metadataentry) · [`MetadataSection`](#struct-metadatasection) · [`SepClaim`](#struct-sepclaim) · [`SepClaimAnalysis`](#struct-sepclaimanalysis) · [`Spec`](#struct-spec)

**Enum** [`InvalidSepClaimReason`](#enum-invalidsepclaimreason) · [`StructFields`](#enum-structfields)

**Function** [`custom_sections`](#function-custom_sections) · [`decode_section`](#function-decode_section) · [`enum_name`](#function-enum_name) · [`map`](#function-map) · [`normalized_entry`](#function-normalized_entry) · [`option`](#function-option) · [`result`](#function-result) · [`tuple`](#function-tuple) · [`type_name`](#function-type_name) · [`user_type`](#function-user_type) · [`vector`](#function-vector)

## Struct BoundValue

An encoded value carrying the identity of the schema that produced it.

`pub struct BoundValue` · [Source](../../../stellar-colibri/src/spec/codec/mod.rs#L32)

| Method | Behavior |
| --- | --- |
| [`pub fn to_xdr(&self) -> Result<Vec<u8>>`](../../../stellar-colibri/src/spec/codec/mod.rs#L38) | Encode the validated value without converting through JSON. |
| [`pub fn to_base64(&self) -> Result<String>`](../../../stellar-colibri/src/spec/codec/mod.rs#L42) | Return the validated XDR as standard base64. |
| [`pub fn to_hex(&self) -> Result<String>`](../../../stellar-colibri/src/spec/codec/mod.rs#L46) | Return the validated XDR as hexadecimal. |
| [`pub fn raw(&self) -> &ScVal`](../../../stellar-colibri/src/spec/codec/mod.rs#L50) | Borrow the validated Soroban value, preserving the binding. |
| [`pub fn into_raw(self) -> ScVal`](../../../stellar-colibri/src/spec/codec/mod.rs#L54) | Consume the binding and return the untagged protocol value. |
| [`pub fn identity(&self) -> [u8; 32]`](../../../stellar-colibri/src/spec/codec/mod.rs#L58) | Identity of the ABI type and its reachable declarations. |

## Struct Codec

Reusable encoder and decoder bound to a resolved ABI type.

`pub struct Codec` · [Source](../../../stellar-colibri/src/spec/codec/mod.rs#L65)

| Method | Behavior |
| --- | --- |
| [`pub fn ty(&self) -> &ScSpecTypeDef`](../../../stellar-colibri/src/spec/codec/mod.rs#L82) | Borrow the root protocol declaration. |
| [`pub fn with_struct_fields(self, policy: StructFields) -> Self`](../../../stellar-colibri/src/spec/codec/mod.rs#L87) | Choose a read policy for named structs, including nested values. |
| [`pub fn identity(&self) -> [u8; 32]`](../../../stellar-colibri/src/spec/codec/mod.rs#L92) | Return the identity of the complete reachable schema. |
| [`pub fn encode(&self, data: &Value) -> Result<ScVal>`](../../../stellar-colibri/src/spec/codec/mod.rs#L97) | Encode a dynamic JSON input using the ABI’s exact numeric widths and discriminants. |
| [`pub fn decode(&self, data: &ScVal) -> Result<Value>`](../../../stellar-colibri/src/spec/codec/mod.rs#L101) | Validate the Soroban value and project it to the ABI’s JSON representation. |
| [`pub fn validate(&self, data: &ScVal) -> Result<()>`](../../../stellar-colibri/src/spec/codec/mod.rs#L105) | Check the entire value without exposing a converted result. |
| [`pub fn bind(&self, data: &Value) -> Result<BoundValue>`](../../../stellar-colibri/src/spec/codec/mod.rs#L109) | Encode a dynamic value and retain this codec’s identity. |
| [`pub fn bind_native(&self, data: &impl SorobanValue) -> Result<BoundValue>`](../../../stellar-colibri/src/spec/codec/mod.rs#L116) | Encode and validate a native value before attaching the schema identity. |
| [`pub fn from_xdr(&self, input: XdrInput<'_, ScVal>) -> Result<BoundValue>`](../../../stellar-colibri/src/spec/codec/mod.rs#L120) | Decode wire data, then check it against this codec's exact schema. |
| [`pub fn from_scval(&self, raw: ScVal) -> Result<BoundValue>`](../../../stellar-colibri/src/spec/codec/mod.rs#L124) | Check and retain an owned value without re-encoding it. |
| [`pub fn accept<'a>(&self, value: &'a BoundValue) -> Result<&'a ScVal>`](../../../stellar-colibri/src/spec/codec/mod.rs#L131) | Require both an identical schema and a valid value under the current field policy. |

## Struct ContractError

An error case from an ABI error enum.

`pub struct ContractError` · [Source](../../../stellar-colibri/src/spec/mod.rs#L223)

| Public field | Behavior |
| --- | --- |
| [`enum_name: String`](../../../stellar-colibri/src/spec/mod.rs#L225) | Name of the declaring error enum. |
| [`name: String`](../../../stellar-colibri/src/spec/mod.rs#L227) | Symbolic case name. |
| [`code: u32`](../../../stellar-colibri/src/spec/mod.rs#L229) | Contract-local error number. |
| [`doc: String`](../../../stellar-colibri/src/spec/mod.rs#L231) | Documentation embedded by the contract author. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/spec/mod.rs#L222) | Write the value through a Serde serializer. |

## Struct ContractMetadata

Contract metadata in both original section and flattened entry order.

`pub struct ContractMetadata` · [Source](../../../stellar-colibri/src/spec/metadata.rs#L11)

[Default implementation](../../../stellar-colibri/src/spec/metadata.rs#L10).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`sections: Vec<MetadataSection>`](../../../stellar-colibri/src/spec/metadata.rs#L13) | `Vec::new()` | All decoded sections with their individual entry lists. |
| [`entries: Vec<MetadataEntry>`](../../../stellar-colibri/src/spec/metadata.rs#L15) | `Vec::new()` | All entries in encounter order, including duplicate keys. |

| Method | Behavior |
| --- | --- |
| [`pub fn from_wasm(wasm: &[u8]) -> Result<Self>`](../../../stellar-colibri/src/spec/metadata.rs#L41) | Decode embedded contract metadata and retain repeated sections and keys. |
| [`pub fn sep_claims(&self) -> SepClaimAnalysis`](../../../stellar-colibri/src/spec/metadata.rs#L64) | Analyze comma-separated `sep` entries independently of ABI compatibility. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/spec/metadata.rs#L10) | Write the value through a Serde serializer. |

## Function custom_sections

Return validated custom sections in module order. Use the supplied diagnostic for malformed modules so callers can distinguish metadata and ABI failures.

`pub fn custom_sections<'a>(bytes: &'a [u8], name: &str, code: ErrorCode) -> Result<Vec<&'a [u8]>>` · [Source](../../../stellar-colibri/src/spec/mod.rs#L21)

## Function decode_section

Decode a concatenated stream of XDR entries in a contract custom section.

`pub fn decode_section<T: ReadXdr>(bytes: &[u8], index: usize, code: ErrorCode) -> Result<Vec<T>>` · [Source](../../../stellar-colibri/src/spec/mod.rs#L34)

## Function enum_name

Resolve a member of an enum or contract error definition.

`pub fn enum_name(entry: &ScSpecEntry, code: u32) -> Option<String>` · [Source](../../../stellar-colibri/src/spec/mod.rs#L289)

## Struct InvalidSepClaim

A rejected token retained for diagnostic reporting.

`pub struct InvalidSepClaim` · [Source](../../../stellar-colibri/src/spec/metadata.rs#L100)

| Public field | Behavior |
| --- | --- |
| [`value: String`](../../../stellar-colibri/src/spec/metadata.rs#L102) | Rejected text including original whitespace. |
| [`reason: InvalidSepClaimReason`](../../../stellar-colibri/src/spec/metadata.rs#L104) | Specific validation failure. |
| [`value_index: usize`](../../../stellar-colibri/src/spec/metadata.rs#L106) | Position within the original comma-separated entry. |
| [`metadata: MetadataEntry`](../../../stellar-colibri/src/spec/metadata.rs#L108) | Complete containing metadata record. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/spec/metadata.rs#L98) | Write the value through a Serde serializer. |

## Enum InvalidSepClaimReason

Reason a declared SEP identifier cannot be interpreted portably.

`pub enum InvalidSepClaimReason` · [Source](../../../stellar-colibri/src/spec/metadata.rs#L113)

| Variant and payload | Behavior |
| --- | --- |
| [`Empty`](../../../stellar-colibri/src/spec/metadata.rs#L115) | Empty item in a claim list. |
| [`InvalidIdentifier`](../../../stellar-colibri/src/spec/metadata.rs#L117) | Expected a positive decimal integer without leading zeros. |
| [`UnsafeIdentifier`](../../../stellar-colibri/src/spec/metadata.rs#L119) | Number exceeds the cross-language safe integer range. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/spec/metadata.rs#L111) | Write the value through a Serde serializer. |

## Function map

Construct a map declaration with explicit key and value types.

`pub fn map(key: ScSpecTypeDef, value: ScSpecTypeDef) -> ScSpecTypeDef` · [Source](../../../stellar-colibri/src/spec/mod.rs#L272)

## Struct MetadataEntry

Original key and value paired with their position in the Wasm metadata.

`pub struct MetadataEntry` · [Source](../../../stellar-colibri/src/spec/metadata.rs#L28)

| Public field | Behavior |
| --- | --- |
| [`key: String`](../../../stellar-colibri/src/spec/metadata.rs#L30) | Metadata key before any interpretation. |
| [`value: String`](../../../stellar-colibri/src/spec/metadata.rs#L32) | Unmodified metadata text. |
| [`section_index: usize`](../../../stellar-colibri/src/spec/metadata.rs#L34) | Position of the containing metadata section. |
| [`entry_index: usize`](../../../stellar-colibri/src/spec/metadata.rs#L36) | Position within the section. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/spec/metadata.rs#L26) | Write the value through a Serde serializer. |

## Struct MetadataSection

One embedded contract metadata section.

`pub struct MetadataSection` · [Source](../../../stellar-colibri/src/spec/metadata.rs#L19)

| Public field | Behavior |
| --- | --- |
| [`index: usize`](../../../stellar-colibri/src/spec/metadata.rs#L21) | Position among the metadata sections. |
| [`entries: Vec<MetadataEntry>`](../../../stellar-colibri/src/spec/metadata.rs#L23) | Entries in the order encoded in this section. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/spec/metadata.rs#L18) | Write the value through a Serde serializer. |

## Function normalized_entry

A structural copy suitable for ABI comparison. Comments and library labels may change independently of contract-call semantics.

`pub fn normalized_entry(entry: &ScSpecEntry) -> ScSpecEntry` · [Source](../../../stellar-colibri/src/spec/codec/mod.rs#L206)

## Function option

Wrap a type in an optional declaration.

`pub fn option(ty: ScSpecTypeDef) -> ScSpecTypeDef` · [Source](../../../stellar-colibri/src/spec/mod.rs#L253)

## Function result

Construct a result with separate success and failure declarations.

`pub fn result(ok: ScSpecTypeDef, err: ScSpecTypeDef) -> ScSpecTypeDef` · [Source](../../../stellar-colibri/src/spec/mod.rs#L259)

## Struct SepClaim

One accepted numeric claim and its supporting metadata.

`pub struct SepClaim` · [Source](../../../stellar-colibri/src/spec/metadata.rs#L89)

| Public field | Behavior |
| --- | --- |
| [`sep: u64`](../../../stellar-colibri/src/spec/metadata.rs#L91) | Positive SEP identifier. |
| [`value_index: usize`](../../../stellar-colibri/src/spec/metadata.rs#L93) | Zero-based position within the comma-separated value. |
| [`metadata: MetadataEntry`](../../../stellar-colibri/src/spec/metadata.rs#L95) | Metadata entry containing this declaration. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/spec/metadata.rs#L87) | Write the value through a Serde serializer. |

## Struct SepClaimAnalysis

Valid, duplicate and rejected standards claims from the metadata.

`pub struct SepClaimAnalysis` · [Source](../../../stellar-colibri/src/spec/metadata.rs#L78)

[Default implementation](../../../stellar-colibri/src/spec/metadata.rs#L76).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`seps: Vec<u64>`](../../../stellar-colibri/src/spec/metadata.rs#L80) | `Vec::new()` | Distinct accepted SEP numbers in order of first appearance. |
| [`invalid_claims: Vec<InvalidSepClaim>`](../../../stellar-colibri/src/spec/metadata.rs#L84) | `Vec::new()` | Invalid declarations with their original positions. |
| [`claims: Vec<SepClaim>`](../../../stellar-colibri/src/spec/metadata.rs#L82) | `Vec::new()` | All valid occurrences, including repeats. |

| Method | Behavior |
| --- | --- |
| [`pub fn claims(&self, sep: u64) -> Result<bool>`](../../../stellar-colibri/src/spec/metadata.rs#L157) | Check a valid numeric SEP against declared claims. ABI conformance is independent. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/spec/metadata.rs#L76) | Write the value through a Serde serializer. |

## Struct Spec

Immutable snapshot. Instances can be shared between independent clients. Read the interface once with `Self::from_wasm` and keep it with the matching executable version. Names, parameter order and integer widths are part of the ABI. Here a minimal declaration lets a test check argument conversion without a ledger.

`pub struct Spec(/* private fields */);` · [Source](../../../stellar-colibri/src/spec/mod.rs#L69)

[Default implementation](../../../stellar-colibri/src/spec/mod.rs#L68).

| Method | Behavior |
| --- | --- |
| [`pub fn analyze_interface(&self, standard: &StandardProvider) -> InterfaceAnalysis`](../../../stellar-colibri/src/interface/mod.rs#L172) | Compare required functions and types and list missing, incompatible and additional declarations. |
| [`pub fn matches_interface(&self, standard: &StandardProvider) -> bool`](../../../stellar-colibri/src/interface/mod.rs#L183) | Test whether the specification satisfies every required signature and type. |
| [`pub fn new(entries: impl Into<Arc<[ScSpecEntry]>>) -> Self`](../../../stellar-colibri/src/spec/mod.rs#L72) | Create a cheaply shared specification from already decoded entries. |
| [`pub fn entries(&self) -> &[ScSpecEntry]`](../../../stellar-colibri/src/spec/mod.rs#L76) | Borrow all ABI entries in original order. |
| [`pub fn from_wasm(wasm: &[u8]) -> Result<Self>`](../../../stellar-colibri/src/spec/mod.rs#L80) | Extract and concatenate all `contractspecv0` sections, rejecting a missing spec. |
| [`pub fn from_xdr(bytes: &[u8]) -> Result<Self>`](../../../stellar-colibri/src/spec/mod.rs#L92) | Decode the concatenated XDR entry stream of a contract specification. |
| [`pub fn from_base64(entries: &[impl AsRef<str>]) -> Result<Self>`](../../../stellar-colibri/src/spec/mod.rs#L96) | Assemble a spec from one base64 XDR string per entry. |
| [`pub fn to_base64(&self) -> Result<Vec<String>>`](../../../stellar-colibri/src/spec/mod.rs#L104) | Return one base64 XDR value per declaration. |
| [`pub fn to_xdr(&self) -> Result<Vec<u8>>`](../../../stellar-colibri/src/spec/mod.rs#L108) | Encode an ordered stream of specification entries for embedding in Wasm. |
| [`pub fn functions(&self) -> impl Iterator<Item = &ScSpecFunctionV0>`](../../../stellar-colibri/src/spec/mod.rs#L118) | Iterate function and constructor declarations. |
| [`pub fn events(&self) -> impl Iterator<Item = &ScSpecEventV0>`](../../../stellar-colibri/src/spec/mod.rs#L125) | Iterate event declarations, preserving duplicate names. |
| [`pub fn function(&self, name: &str) -> Result<&ScSpecFunctionV0>`](../../../stellar-colibri/src/spec/mod.rs#L132) | Require exactly one function with the given ABI name. |
| [`pub fn find_type(&self, name: &str) -> Result<&ScSpecEntry>`](../../../stellar-colibri/src/spec/mod.rs#L145) | Resolve an unambiguous user-defined type by its original name. |
| [`pub fn errors(&self) -> BTreeMap<u32, Vec<ContractError>>`](../../../stellar-colibri/src/spec/mod.rs#L156) | Retain all matching error definitions. A number alone can be ambiguous. |
| [`pub fn codec(&self, ty: &ScSpecTypeDef) -> Result<Codec>`](../../../stellar-colibri/src/spec/mod.rs#L173) | Compile the requested ABI type and its transitive dependencies. |
| [`pub fn custom(&self, name: &str) -> Result<Codec>`](../../../stellar-colibri/src/spec/mod.rs#L177) | Compile a codec for a named user-defined contract type. |
| [`pub fn encode_arguments(&self, method: &str, arguments: &Value) -> Result<Vec<ScVal>>`](../../../stellar-colibri/src/spec/mod.rs#L182) | Encode a JSON object by ABI field order. Integers preserve their full precision. Byte strings are arrays and maps use ordered entry pairs. |
| [`pub fn validate_arguments(&self, method: &str, arguments: &[ScVal]) -> Result<()>`](../../../stellar-colibri/src/spec/mod.rs#L200) | Check positional arguments supplied by a native Rust client. |
| [`pub fn decode_result(&self, method: &str, raw: &ScVal) -> Result<Value>`](../../../stellar-colibri/src/spec/mod.rs#L212) | Decode a method’s declared result, requiring a void value for a method without output. |

## Enum StructFields

Evolution tolerates additional fields and absent optional fields on reads. Both policies reject unrecognized names when writing.

`pub enum StructFields` · [Source](../../../stellar-colibri/src/spec/codec/mod.rs#L22)

[Default implementation](../../../stellar-colibri/src/spec/codec/mod.rs#L21) selects `StructFields::Evolution`.

| Variant and payload | Behavior |
| --- | --- |
| [`Evolution`](../../../stellar-colibri/src/spec/codec/mod.rs#L25) | Tolerate additional fields and absent optional fields on reads. |
| [`Strict`](../../../stellar-colibri/src/spec/codec/mod.rs#L27) | Require the exact declared field set on reads. |

## Function tuple

Build an ordered fixed-arity tuple within the protocol bound.

`pub fn tuple(types: Vec<ScSpecTypeDef>) -> Result<ScSpecTypeDef>` · [Source](../../../stellar-colibri/src/spec/mod.rs#L279)

## Function type_name

Borrow the UTF-8 name of a user-defined type, if present.

`pub fn type_name(entry: &ScSpecEntry) -> Option<&str>` · [Source](../../../stellar-colibri/src/spec/mod.rs#L235)

## Function user_type

Build a named ABI type reference within the XDR length bound.

`pub fn user_type(name: &str) -> Result<ScSpecTypeDef>` · [Source](../../../stellar-colibri/src/spec/mod.rs#L246)

## Function vector

Construct a variable-length collection of one element type.

`pub fn vector(element: ScSpecTypeDef) -> ScSpecTypeDef` · [Source](../../../stellar-colibri/src/spec/mod.rs#L266)
