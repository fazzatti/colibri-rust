# stellar_colibri_bindgen

[API reference](../README.md) · [Generate a module or a Cargo package](../../guides/bindings.md)

Import this crate as `stellar_colibri_bindgen`. Select a module for its complete signatures. The re-exports below are shorter paths to those same definitions.

## Walkthroughs

- [Call generated methods and handle ABI changes](../../guides/generated.md)

## Modules

| Module | Purpose |
| --- | --- |
| [`cli`](cli.md) | Scriptable administration of binding generation. The interactive wizard and noninteractive automation share the same validation and output path. |

## On this page

**Type alias** [`BindingError`](#type-alias-bindingerror)

**Struct** [`BindingProvenance`](#struct-bindingprovenance) · [`GenerateBindingsOptions`](#struct-generatebindingsoptions) · [`GeneratedBindings`](#struct-generatedbindings) · [`LoadedBindingSource`](#struct-loadedbindingsource) · [`MethodBinding`](#struct-methodbinding) · [`WriteBindingsOptions`](#struct-writebindingsoptions) · [`WriteBindingsResult`](#struct-writebindingsresult)

**Enum** [`BindingSource`](#enum-bindingsource) · [`Output`](#enum-output) · [`SourceKind`](#enum-sourcekind)

**Function** [`check_directory`](#function-check_directory) · [`default_client_name`](#function-default_client_name) · [`generate_bindings`](#function-generate_bindings) · [`load_binding_source`](#function-load_binding_source) · [`method_bindings`](#function-method_bindings) · [`validate_client_name`](#function-validate_client_name) · [`validate_package_name`](#function-validate_package_name) · [`write_bindings`](#function-write_bindings)

**Constant** [`BINDING_ERRORS`](#constant-binding_errors) · [`GENERATED_MARKER`](#constant-generated_marker)

**Import** [`CBG_001`](#import-cbg_001) · [`CBG_002`](#import-cbg_002) · [`CBG_003`](#import-cbg_003) · [`CBG_004`](#import-cbg_004) · [`CBG_005`](#import-cbg_005) · [`Spec`](#import-spec)

## Constant BINDING_ERRORS

Stable diagnostics for configuration, encoding, source, write and CLI failures.

`pub const BINDING_ERRORS: [ErrorCode; 5];` · [Source](../../../stellar-colibri-bindgen/src/lib.rs#L21)

## Type alias BindingError

Binding generator failures share Colibri’s typed error and source chain.

`pub type BindingError = ColibriError;` · [Source](../../../stellar-colibri-bindgen/src/lib.rs#L23)

## Struct BindingProvenance

Information identifying the code used during binding generation.

`pub struct BindingProvenance` · [Source](../../../stellar-colibri-bindgen/src/source.rs#L41)

| Public field | Behavior |
| --- | --- |
| [`kind: SourceKind`](../../../stellar-colibri-bindgen/src/source.rs#L43) | Source selection mode. |
| [`wasm_hash: Option<String>`](../../../stellar-colibri-bindgen/src/source.rs#L46) | Hexadecimal hash of the loaded Wasm, when available. |
| [`contract_id: Option<ContractId>`](../../../stellar-colibri-bindgen/src/source.rs#L49) | Address of the deployed instance when loading by contract. |
| [`snapshot: Option<LoadedContractSnapshot>`](../../../stellar-colibri-bindgen/src/source.rs#L52) | Separate network observations for the instance, reference and code as applicable. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-bindgen/src/source.rs#L39) | Write the value through a Serde serializer. |

## Enum BindingSource

Source from which to resolve one immutable contract specification.

`pub enum BindingSource` · [Source](../../../stellar-colibri-bindgen/src/source.rs#L5)

| Variant and payload | Behavior |
| --- | --- |
| [`Wasm(Vec<u8>)`](../../../stellar-colibri-bindgen/src/source.rs#L7) | Complete local Wasm, including its embedded spec. |
| [`Spec(Spec)`](../../../stellar-colibri-bindgen/src/source.rs#L9) | Already decoded specification, with no network access. |
| [`Contract { client: Client, id: ContractId }`](../../../stellar-colibri-bindgen/src/source.rs#L11) | Deployed contract with a potentially upgradeable executable. `client` Client for contract and Wasm lookups. `id` Contract whose current executable defines the interface. |
| [`Hash { client: Client, hash: Hash }`](../../../stellar-colibri-bindgen/src/source.rs#L18) | Code selected by its network Wasm hash. `client` Client for the ledger hosting this module. `hash` SHA-256 code hash to fetch and verify. |

| Method | Behavior |
| --- | --- |
| [`pub fn file(path: &Path) -> Result<Self>`](../../../stellar-colibri-bindgen/src/source.rs#L77) | Read a local Wasm file into memory, deferring ABI extraction until loading. |

## Import CBG_001

Re-export of [`stellar_colibri::error::codes::CBG_001`](../runtime/error-codes.md#binding-generation). Both import paths refer to the same definition. [Import](../../../stellar-colibri-bindgen/src/lib.rs#L17)

## Import CBG_002

Re-export of [`stellar_colibri::error::codes::CBG_002`](../runtime/error-codes.md#binding-generation). Both import paths refer to the same definition. [Import](../../../stellar-colibri-bindgen/src/lib.rs#L17)

## Import CBG_003

Re-export of [`stellar_colibri::error::codes::CBG_003`](../runtime/error-codes.md#binding-generation). Both import paths refer to the same definition. [Import](../../../stellar-colibri-bindgen/src/lib.rs#L17)

## Import CBG_004

Re-export of [`stellar_colibri::error::codes::CBG_004`](../runtime/error-codes.md#binding-generation). Both import paths refer to the same definition. [Import](../../../stellar-colibri-bindgen/src/lib.rs#L17)

## Import CBG_005

Re-export of [`stellar_colibri::error::codes::CBG_005`](../runtime/error-codes.md#binding-generation). Both import paths refer to the same definition. [Import](../../../stellar-colibri-bindgen/src/lib.rs#L17)

## Function check_directory

Reject an empty destination, a final symlink or an existing non-directory.

`pub fn check_directory(path: &Path) -> Result<()>` · [Source](../../../stellar-colibri-bindgen/src/output.rs#L49)

## Function default_client_name

Suggest a valid Rust client name based on a Wasm filename when possible.

`pub fn default_client_name(path: Option<&str>) -> String` · [Source](../../../stellar-colibri-bindgen/src/names.rs#L151)

## Function generate_bindings

Render a client as an embeddable Rust module or as a standalone Cargo crate. Calling this function never writes files or performs network requests.

`pub fn generate_bindings(spec: &Spec, options: &GenerateBindingsOptions) -> Result<GeneratedBindings>` · [Source](../../../stellar-colibri-bindgen/src/generate/mod.rs#L44)

## Struct GenerateBindingsOptions

Names, output layout and optional origin information for one generation plan. Choose `Output::Files` for a module inside an existing crate. To generate an independent library, use `Output::Package` and supply a Cargo package name. `Self::validate` checks that combination before any project or Wasm is loaded.

`pub struct GenerateBindingsOptions` · [Source](../../../stellar-colibri-bindgen/src/lib.rs#L63)

[Default implementation](../../../stellar-colibri-bindgen/src/lib.rs#L75).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`client_name: String`](../../../stellar-colibri-bindgen/src/lib.rs#L65) | `"ContractClient"` | Public Rust type used to call the contract. |
| [`output: Output`](../../../stellar-colibri-bindgen/src/lib.rs#L67) | `Output::Files` | Module files or a complete Cargo package. |
| [`package_name: Option<String>`](../../../stellar-colibri-bindgen/src/lib.rs#L69) | `None` | Required for package output and omitted for module output. |
| [`include_colibri: bool`](../../../stellar-colibri-bindgen/src/lib.rs#L71) | `true` | Include the convenience re-export of the Colibri runtime. |
| [`provenance: Option<BindingProvenance>`](../../../stellar-colibri-bindgen/src/lib.rs#L73) | `None` | Optional source observation saved with the generated code. |

| Method | Behavior |
| --- | --- |
| [`pub fn from_json(text: &str) -> Result<Self>`](../../../stellar-colibri-bindgen/src/lib.rs#L88) | Parse a camel-case JSON configuration, rejecting unknown options. |
| [`pub fn validate(&self) -> Result<()>`](../../../stellar-colibri-bindgen/src/names.rs#L138) | Check both client naming and the selected package or module layout. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-bindgen/src/lib.rs#L61) | Write the value through a Serde serializer. |

## Constant GENERATED_MARKER

Ownership marker checked before replacing an existing generated file.

`pub const GENERATED_MARKER: &str = "// Generated by stellar-colibri-bindgen. Regenerate instead of editing.";` · [Source](../../../stellar-colibri-bindgen/src/lib.rs#L25)

## Struct GeneratedBindings

In-memory plan ready for review before making any filesystem changes.

`pub struct GeneratedBindings` · [Source](../../../stellar-colibri-bindgen/src/lib.rs#L94)

[Default implementation](../../../stellar-colibri-bindgen/src/lib.rs#L93).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`files: BTreeMap<String, String>`](../../../stellar-colibri-bindgen/src/lib.rs#L96) | `BTreeMap::new()` | Deterministic outputs, replaceable only with explicit force and a marker. |
| [`scaffold: BTreeMap<String, String>`](../../../stellar-colibri-bindgen/src/lib.rs#L98) | `BTreeMap::new()` | Created once and never overwritten by a later generation. |
| [`warnings: Vec<String>`](../../../stellar-colibri-bindgen/src/lib.rs#L100) | `Vec::new()` | Nonfatal issues, including resolved name collisions. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-bindgen/src/lib.rs#L93) | Write the value through a Serde serializer. |

## Function load_binding_source

Loading a deployed contract uses the same executable resolution and hash check as a regular contract. A local Wasm or immutable spec never uses RPC.

`pub async fn load_binding_source(source: BindingSource) -> Result<LoadedBindingSource>` · [Source](../../../stellar-colibri-bindgen/src/source.rs#L106)

## Struct LoadedBindingSource

Resolved spec and origin ready to pass to the generator.

`pub struct LoadedBindingSource` · [Source](../../../stellar-colibri-bindgen/src/source.rs#L56)

| Public field | Behavior |
| --- | --- |
| [`spec: Spec`](../../../stellar-colibri-bindgen/src/source.rs#L58) | Immutable ABI definitions. |
| [`provenance: BindingProvenance`](../../../stellar-colibri-bindgen/src/source.rs#L60) | Provenance describing this load. |

## Function method_bindings

Resolve reserved and normalized names without taking another method's preferred spelling. All generated methods still dispatch the original name.

`pub fn method_bindings(spec: &Spec) -> Result<Vec<MethodBinding>>` · [Source](../../../stellar-colibri-bindgen/src/names.rs#L234)

## Struct MethodBinding

Distinct Rust names generated for an original ABI function.

`pub struct MethodBinding` · [Source](../../../stellar-colibri-bindgen/src/names.rs#L206)

| Public field | Behavior |
| --- | --- |
| [`name: String`](../../../stellar-colibri-bindgen/src/names.rs#L208) | Exact on-chain function symbol. |
| [`method: String`](../../../stellar-colibri-bindgen/src/names.rs#L210) | Rust method on the generated client. |
| [`input: String`](../../../stellar-colibri-bindgen/src/names.rs#L212) | Rust argument record type. |
| [`constant: String`](../../../stellar-colibri-bindgen/src/names.rs#L214) | Public constant for the ABI symbol. |
| [`collision: bool`](../../../stellar-colibri-bindgen/src/names.rs#L216) | Whether the generator had to disambiguate a preferred name. |

## Enum Output

The generator uses Cargo-native package and module layouts.

`pub enum Output` · [Source](../../../stellar-colibri-bindgen/src/lib.rs#L36)

[Default implementation](../../../stellar-colibri-bindgen/src/lib.rs#L34) selects `Output::Files`.

| Variant and payload | Behavior |
| --- | --- |
| [`Files`](../../../stellar-colibri-bindgen/src/lib.rs#L39) | Generate a module for inclusion in an existing Rust source tree. |
| [`Package`](../../../stellar-colibri-bindgen/src/lib.rs#L41) | Generate a separate Cargo library with editable scaffolding. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-bindgen/src/lib.rs#L34) | Write the value through a Serde serializer. |

## Enum SourceKind

Origin recorded for a generated binding.

`pub enum SourceKind` · [Source](../../../stellar-colibri-bindgen/src/source.rs#L28)

| Variant and payload | Behavior |
| --- | --- |
| [`Wasm`](../../../stellar-colibri-bindgen/src/source.rs#L30) | Local Wasm bytes. |
| [`Spec`](../../../stellar-colibri-bindgen/src/source.rs#L32) | In-memory specification. |
| [`Contract`](../../../stellar-colibri-bindgen/src/source.rs#L34) | Address-based deployment lookup. |
| [`Hash`](../../../stellar-colibri-bindgen/src/source.rs#L36) | Hash-based code lookup. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-bindgen/src/source.rs#L26) | Write the value through a Serde serializer. |

## Import Spec

Re-export of [`stellar_colibri::Spec`](../runtime/spec.md#struct-spec). Both import paths refer to the same definition. [Import](../../../stellar-colibri-bindgen/src/lib.rs#L16)

## Function validate_client_name

Require a valid unreserved ASCII Rust identifier beginning with an uppercase letter.

`pub fn validate_client_name(name: &str) -> Result<()>` · [Source](../../../stellar-colibri-bindgen/src/names.rs#L108)

## Function validate_package_name

Require a Cargo package name whose normalized library identifier is usable by the generated code.

`pub fn validate_package_name(name: &str) -> Result<()>` · [Source](../../../stellar-colibri-bindgen/src/names.rs#L118)

## Function write_bindings

Preflight the entire plan before creating a directory. Each file is written using a temporary sibling and a single rename. Only generated files carrying the exact marker are replaceable. Existing package scaffolding is left alone.

`pub fn write_bindings(plan: &GeneratedBindings, options: &WriteBindingsOptions) -> Result<WriteBindingsResult>` · [Source](../../../stellar-colibri-bindgen/src/output.rs#L123)

## Struct WriteBindingsOptions

Destination and overwrite policy for an inspected binding plan.

`pub struct WriteBindingsOptions` · [Source](../../../stellar-colibri-bindgen/src/output.rs#L10)

| Public field | Behavior |
| --- | --- |
| [`directory: PathBuf`](../../../stellar-colibri-bindgen/src/output.rs#L12) | Directory under which every planned relative path is written. |
| [`force: bool`](../../../stellar-colibri-bindgen/src/output.rs#L14) | Permit replacement of marked generated files. Editable scaffold files survive. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(path: impl Into<PathBuf>) -> Self`](../../../stellar-colibri-bindgen/src/output.rs#L18) | Choose a destination with replacement disabled. |

## Struct WriteBindingsResult

File-level outcome of writing a binding plan.

`pub struct WriteBindingsResult` · [Source](../../../stellar-colibri-bindgen/src/output.rs#L27)

[Default implementation](../../../stellar-colibri-bindgen/src/output.rs#L26).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`written: Vec<String>`](../../../stellar-colibri-bindgen/src/output.rs#L29) | `Vec::new()` | Relative paths created or regenerated. |
| [`preserved: Vec<String>`](../../../stellar-colibri-bindgen/src/output.rs#L31) | `Vec::new()` | Existing scaffold paths deliberately left unchanged. |
