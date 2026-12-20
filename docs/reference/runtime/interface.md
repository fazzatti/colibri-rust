# stellar_colibri::interface

[API reference](../README.md) · [Deploy code and inspect an interface](../../guides/deploy.md)

Structural conformance and independent SEP-47 metadata claims. `spec.analyze_interface(standards::SEP41.latest())` checks parameter names, order, nested types and outputs. Extra methods or user types are allowed. For SEP-57 select a component under `standards::SEP57.reference` or explicitly opt into `standards::SEP57.minimum`.

## Modules

| Module | Purpose |
| --- | --- |
| [`standards`](interface-standards.md) | Versioned interface definitions. `latest()` refers to the pinned reference corpus. Select `version("0.3.0")` for an explicit historical target. |

## On this page

**Struct** [`ClaimInspection`](#struct-claiminspection) · [`Difference`](#struct-difference) · [`Function`](#struct-function) · [`FunctionMismatch`](#struct-functionmismatch) · [`Interface`](#struct-interface) · [`InterfaceAnalysis`](#struct-interfaceanalysis) · [`Parameter`](#struct-parameter) · [`StandardIdentity`](#struct-standardidentity) · [`StandardInspection`](#struct-standardinspection) · [`StandardProvider`](#struct-standardprovider) · [`TypeId`](#struct-typeid) · [`TypeMismatch`](#struct-typemismatch) · [`UserType`](#struct-usertype)

**Enum** [`Requirement`](#enum-requirement) · [`TypeKind`](#enum-typekind)

**Function** [`inspect_standards`](#function-inspect_standards) · [`normalize`](#function-normalize)

## Struct ClaimInspection

Contract’s own metadata claim for the inspected standard.

`pub struct ClaimInspection` · [Source](../../../stellar-colibri/src/interface/mod.rs#L79)

| Public field | Behavior |
| --- | --- |
| [`declared: bool`](../../../stellar-colibri/src/interface/mod.rs#L81) | Whether at least one matching declaration exists. |
| [`declarations: Vec<SepClaim>`](../../../stellar-colibri/src/interface/mod.rs#L83) | Individual matching claims, including duplicates. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/interface/mod.rs#L78) | Write the value through a Serde serializer. |

## Struct Difference

A leaf-level difference. Missing keys are omitted, distinct from JSON null.

`pub struct Difference` · [Source](../../../stellar-colibri/src/interface/mod.rs#L22)

| Public field | Behavior |
| --- | --- |
| [`path: String`](../../../stellar-colibri/src/interface/mod.rs#L24) | Location of this difference within the compared declaration. |
| [`expected: Option<Value>`](../../../stellar-colibri/src/interface/mod.rs#L27) | Required representation. |
| [`actual: Option<Value>`](../../../stellar-colibri/src/interface/mod.rs#L30) | Observed representation in the contract. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/interface/mod.rs#L21) | Write the value through a Serde serializer. |

## Struct Function

Ordered ABI signature of a required method.

`pub struct Function` · [Source](../../../stellar-colibri/src/interface/definition.rs#L47)

| Public field | Behavior |
| --- | --- |
| [`name: String`](../../../stellar-colibri/src/interface/definition.rs#L49) | Original contract function symbol. |
| [`inputs: Vec<Parameter>`](../../../stellar-colibri/src/interface/definition.rs#L51) | Parameter names and constraints in call order. |
| [`outputs: Vec<Requirement>`](../../../stellar-colibri/src/interface/definition.rs#L53) | Constraints on returned values in declaration order. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(name: &str) -> Self`](../../../stellar-colibri/src/interface/definition.rs#L57) | Begin a signature with no parameters or return values. |
| [`pub fn input(self, name: &str, ty: impl Into<Requirement>) -> Self`](../../../stellar-colibri/src/interface/definition.rs#L66) | Append a named argument and its type requirement. |
| [`pub fn output(self, ty: impl Into<Requirement>) -> Self`](../../../stellar-colibri/src/interface/definition.rs#L75) | Append a return type requirement. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/interface/definition.rs#L46) | Write the value through a Serde serializer. |

## Struct FunctionMismatch

Differences in a function that exists under the expected name.

`pub struct FunctionMismatch` · [Source](../../../stellar-colibri/src/interface/mod.rs#L34)

| Public field | Behavior |
| --- | --- |
| [`name: String`](../../../stellar-colibri/src/interface/mod.rs#L36) | Original function name. |
| [`differences: Vec<Difference>`](../../../stellar-colibri/src/interface/mod.rs#L38) | Specific differences in parameters or results. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/interface/mod.rs#L33) | Write the value through a Serde serializer. |

## Function inspect_standards

Parse one Wasm snapshot for both metadata and spec. Preserve provider order and duplicate claims. No network or signing is involved.

`pub fn inspect_standards(wasm: &[u8], standards: &[&StandardProvider]) -> Result<Vec<StandardInspection>>` · [Source](../../../stellar-colibri/src/interface/mod.rs#L190)

## Struct Interface

Set of function and type obligations for a named interface.

`pub struct Interface` · [Source](../../../stellar-colibri/src/interface/definition.rs#L192)

| Public field | Behavior |
| --- | --- |
| [`id: String`](../../../stellar-colibri/src/interface/definition.rs#L194) | Stable interface identifier. |
| [`name: String`](../../../stellar-colibri/src/interface/definition.rs#L196) | Human-readable interface name. |
| [`functions: Vec<Function>`](../../../stellar-colibri/src/interface/definition.rs#L198) | Required function signatures. |
| [`types: Vec<UserType>`](../../../stellar-colibri/src/interface/definition.rs#L200) | Required user-defined types. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(id: &str, name: &str, functions: impl Into<Vec<Function>>) -> Self`](../../../stellar-colibri/src/interface/definition.rs#L204) | Declare an interface with its initial set of required functions. |
| [`pub fn with_types(self, types: impl Into<Vec<UserType>>) -> Self`](../../../stellar-colibri/src/interface/definition.rs#L214) | Supply user-defined declarations required by this interface. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/interface/definition.rs#L191) | Write the value through a Serde serializer. |

## Struct InterfaceAnalysis

Detailed ABI comparison independent of the contract’s own metadata claims.

`pub struct InterfaceAnalysis` · [Source](../../../stellar-colibri/src/interface/mod.rs#L60)

[Default implementation](../../../stellar-colibri/src/interface/mod.rs#L58).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`matches: bool`](../../../stellar-colibri/src/interface/mod.rs#L63) | `false` | Whether all required functions and types match. Additional declarations are allowed. |
| [`missing_functions: Vec<String>`](../../../stellar-colibri/src/interface/mod.rs#L65) | `Vec::new()` | Required methods absent from the contract. |
| [`incompatible_functions: Vec<FunctionMismatch>`](../../../stellar-colibri/src/interface/mod.rs#L67) | `Vec::new()` | Present methods with incompatible signatures. |
| [`additional_functions: Vec<String>`](../../../stellar-colibri/src/interface/mod.rs#L69) | `Vec::new()` | Contract methods outside the required interface. |
| [`missing_types: Vec<TypeId>`](../../../stellar-colibri/src/interface/mod.rs#L71) | `Vec::new()` | Required custom declarations missing from the spec. |
| [`incompatible_types: Vec<TypeMismatch>`](../../../stellar-colibri/src/interface/mod.rs#L73) | `Vec::new()` | Existing types with incompatible definitions. |
| [`additional_types: Vec<TypeId>`](../../../stellar-colibri/src/interface/mod.rs#L75) | `Vec::new()` | Contract types outside the required interface. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/interface/mod.rs#L58) | Write the value through a Serde serializer. |

## Function normalize

Remove documentation and library aliases recursively, retaining order of struct fields, enum members and union cases.

`pub fn normalize(value: Value) -> Value` · [Source](../../../stellar-colibri/src/interface/definition.rs#L106)

## Struct Parameter

Named function parameter with a type constraint.

`pub struct Parameter` · [Source](../../../stellar-colibri/src/interface/definition.rs#L38)

| Public field | Behavior |
| --- | --- |
| [`name: String`](../../../stellar-colibri/src/interface/definition.rs#L40) | Argument name from the specification. |
| [`requirement: Requirement`](../../../stellar-colibri/src/interface/definition.rs#L43) | Type or shared type variable accepted here. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/interface/definition.rs#L37) | Write the value through a Serde serializer. |

## Enum Requirement

Type constraint on a method parameter or result.

`pub enum Requirement` · [Source](../../../stellar-colibri/src/interface/definition.rs#L6)

| Variant and payload | Behavior |
| --- | --- |
| [`Exact { ty: ScSpecTypeDef }`](../../../stellar-colibri/src/interface/definition.rs#L8) | Require a particular ABI type. `ty` Exact protocol type declaration. |
| [`Variable { name: String, allowed_types: Vec<ScSpecTypeDef> }`](../../../stellar-colibri/src/interface/definition.rs#L14) | Bind a named type consistently across all appearances. `name` Name shared among related parameters and return values. `allowed_types` Candidate types this variable may represent. |

| Method | Behavior |
| --- | --- |
| [`pub fn variable(name: &str, allowed_types: impl Into<Vec<ScSpecTypeDef>>) -> Self`](../../../stellar-colibri/src/interface/definition.rs#L24) | Every occurrence of the same variable must bind to the same type. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/interface/definition.rs#L4) | Write the value through a Serde serializer. |

**Conversions and other implementations**

- [`impl From<ScSpecTypeDef> for Requirement`](../../../stellar-colibri/src/interface/definition.rs#L31)

## Struct StandardIdentity

Identity of the exact standard and interface used for a comparison.

`pub struct StandardIdentity` · [Source](../../../stellar-colibri/src/interface/mod.rs#L88)

| Public field | Behavior |
| --- | --- |
| [`sep: u64`](../../../stellar-colibri/src/interface/mod.rs#L90) | SEP number. |
| [`version: String`](../../../stellar-colibri/src/interface/mod.rs#L92) | Standard revision. |
| [`interface_id: String`](../../../stellar-colibri/src/interface/mod.rs#L94) | Machine-readable identifier for this particular interface. |
| [`interface_name: String`](../../../stellar-colibri/src/interface/mod.rs#L96) | Display name of the interface. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/interface/mod.rs#L86) | Write the value through a Serde serializer. |

## Struct StandardInspection

Independent metadata and structural findings for one standard.

`pub struct StandardInspection` · [Source](../../../stellar-colibri/src/interface/mod.rs#L100)

| Public field | Behavior |
| --- | --- |
| [`standard: StandardIdentity`](../../../stellar-colibri/src/interface/mod.rs#L102) | Revision and interface that were checked. |
| [`claim: ClaimInspection`](../../../stellar-colibri/src/interface/mod.rs#L104) | Whether the contract says it implements the standard. |
| [`interface: InterfaceAnalysis`](../../../stellar-colibri/src/interface/mod.rs#L106) | Whether the contract’s signatures and types satisfy the interface. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/interface/mod.rs#L99) | Write the value through a Serde serializer. |

## Struct StandardProvider

A standards revision paired with one of its interfaces.

`pub struct StandardProvider` · [Source](../../../stellar-colibri/src/interface/definition.rs#L221)

| Public field | Behavior |
| --- | --- |
| [`sep: u64`](../../../stellar-colibri/src/interface/definition.rs#L223) | SEP number. |
| [`version: String`](../../../stellar-colibri/src/interface/definition.rs#L225) | Revision whose ABI is being checked. |
| [`interface: Interface`](../../../stellar-colibri/src/interface/definition.rs#L227) | Specific obligations for this interface. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(sep: u64, version: &str, interface: Interface) -> Self`](../../../stellar-colibri/src/interface/definition.rs#L231) | Bind a SEP number and revision to a custom or standard interface. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/interface/definition.rs#L220) | Write the value through a Serde serializer. |

## Struct TypeId

Name and category used to identify a user-defined type.

`pub struct TypeId` · [Source](../../../stellar-colibri/src/interface/mod.rs#L42)

| Public field | Behavior |
| --- | --- |
| [`name: String`](../../../stellar-colibri/src/interface/mod.rs#L44) | Contract type name. |
| [`kind: TypeKind`](../../../stellar-colibri/src/interface/mod.rs#L46) | Declaration kind. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/interface/mod.rs#L41) | Write the value through a Serde serializer. |

## Enum TypeKind

Distinct kinds of user-defined contract declarations.

`pub enum TypeKind` · [Source](../../../stellar-colibri/src/interface/definition.rs#L83)

| Variant and payload | Behavior |
| --- | --- |
| [`Struct`](../../../stellar-colibri/src/interface/definition.rs#L85) | Named or positional struct. |
| [`Union`](../../../stellar-colibri/src/interface/definition.rs#L87) | Tagged union with optional per-case payloads. |
| [`Enum`](../../../stellar-colibri/src/interface/definition.rs#L89) | Numeric enumeration. |
| [`ErrorEnum`](../../../stellar-colibri/src/interface/definition.rs#L91) | Contract error enumeration. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/interface/definition.rs#L81) | Write the value through a Serde serializer. |

## Struct TypeMismatch

Structural differences in an existing user-defined type.

`pub struct TypeMismatch` · [Source](../../../stellar-colibri/src/interface/mod.rs#L50)

| Public field | Behavior |
| --- | --- |
| [`id: TypeId`](../../../stellar-colibri/src/interface/mod.rs#L53) | Type expected by the interface. |
| [`differences: Vec<Difference>`](../../../stellar-colibri/src/interface/mod.rs#L55) | Specific differences in the normalized declaration. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/interface/mod.rs#L49) | Write the value through a Serde serializer. |

## Struct UserType

Normalized definition of a required contract type.

`pub struct UserType` · [Source](../../../stellar-colibri/src/interface/definition.rs#L95)

| Public field | Behavior |
| --- | --- |
| [`name: String`](../../../stellar-colibri/src/interface/definition.rs#L97) | Type symbol as declared by the ABI. |
| [`kind: TypeKind`](../../../stellar-colibri/src/interface/definition.rs#L99) | Required declaration category. |
| [`definition: Value`](../../../stellar-colibri/src/interface/definition.rs#L101) | Structural representation with documentation and library metadata removed. |

| Method | Behavior |
| --- | --- |
| [`pub fn from_entry(entry: &ScSpecEntry) -> Option<Self>`](../../../stellar-colibri/src/interface/definition.rs#L123) | Project a user-defined spec entry, ignoring unrelated entries. |
| [`pub fn id(&self) -> TypeId`](../../../stellar-colibri/src/interface/definition.rs#L138) | Return this type’s name and category for comparison reports. |
| [`pub fn structure<'a>(name: &str, fields: impl IntoIterator<Item = (&'a str, ScSpecTypeDef)>) -> Self`](../../../stellar-colibri/src/interface/definition.rs#L145) | Describe a structure with fields in ABI order. |
| [`pub fn union<'a>(name: &str, cases: impl IntoIterator<Item = (&'a str, Option<Vec<ScSpecTypeDef>>)>) -> Self`](../../../stellar-colibri/src/interface/definition.rs#L160) | Describe a tagged union using optional tuple payloads for each case. |
| [`pub fn enumeration<'a>(name: &str, cases: impl IntoIterator<Item = (&'a str, u32)>) -> Self`](../../../stellar-colibri/src/interface/definition.rs#L178) | Describe a numeric enumeration with named case values. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/interface/definition.rs#L94) | Write the value through a Serde serializer. |
