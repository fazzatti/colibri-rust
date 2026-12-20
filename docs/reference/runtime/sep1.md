# stellar_colibri::sep1

[API reference](../README.md) · [Discover an anchor and its endpoints](../../guides/discovery.md)

SEP-1 discovery for issuers, validators, currencies and web authentication. Parse a document with `text.parse::<StellarToml>()`, or use `StellarToml::from_domain` to discover the standard HTTPS endpoint. Typed fields are read-only. `StellarToml::raw` preserves extension keys. Typed signing and contract IDs for authentication are always parsed, even when validation is disabled for document inspection.

## On this page

**Struct** [`Currency`](#struct-currency) · [`Documentation`](#struct-documentation) · [`Principal`](#struct-principal) · [`Sep10Config`](#struct-sep10config) · [`Sep10Endpoint`](#struct-sep10endpoint) · [`Sep45Config`](#struct-sep45config) · [`Sep45Endpoint`](#struct-sep45endpoint) · [`StellarToml`](#struct-stellartoml) · [`StellarTomlData`](#struct-stellartomldata) · [`StellarTomlOptions`](#struct-stellartomloptions) · [`Validator`](#struct-validator) · [`WebAuthDiscoveryConfig`](#struct-webauthdiscoveryconfig)

**Enum** [`AnchorAssetType`](#enum-anchorassettype) · [`CurrencyStatus`](#enum-currencystatus)

**Function** [`parse_error`](#function-parse_error) · [`stellar_toml_url`](#function-stellar_toml_url)

**Constant** [`MAX_FILE_SIZE`](#constant-max_file_size)

## Enum AnchorAssetType

Category of the underlying asset represented by an anchored currency.

`pub enum AnchorAssetType` · [Source](../../../stellar-colibri/src/sep1/data.rs#L147)

| Variant and payload | Behavior |
| --- | --- |
| [`Fiat`](../../../stellar-colibri/src/sep1/data.rs#L149) | Government-issued currency. |
| [`Crypto`](../../../stellar-colibri/src/sep1/data.rs#L151) | Cryptocurrency. |
| [`Nft`](../../../stellar-colibri/src/sep1/data.rs#L153) | Non-fungible token. |
| [`Stock`](../../../stellar-colibri/src/sep1/data.rs#L155) | Equity security. |
| [`Bond`](../../../stellar-colibri/src/sep1/data.rs#L157) | Debt instrument. |
| [`Commodity`](../../../stellar-colibri/src/sep1/data.rs#L159) | Physical commodity. |
| [`RealEstate`](../../../stellar-colibri/src/sep1/data.rs#L161) | Real property. |
| [`Other`](../../../stellar-colibri/src/sep1/data.rs#L163) | Publisher explicitly selected the other category. |
| [`Unknown`](../../../stellar-colibri/src/sep1/data.rs#L166) | Category unrecognized by this version of the parser. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/sep1/data.rs#L145) | Write the value through a Serde serializer. |

## Struct Currency

One currency declaration, possibly describing an asset family or pointing to another file.

`pub struct Currency` · [Source](../../../stellar-colibri/src/sep1/data.rs#L172)

[Default implementation](../../../stellar-colibri/src/sep1/data.rs#L170).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`code: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L174) | `None` | Specific asset code. |
| [`issuer: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L176) | `None` | Issuing account address. |
| [`contract: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L178) | `None` | Associated contract address. |
| [`code_template: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L180) | `None` | Pattern describing a family of related asset codes. |
| [`status: Option<CurrencyStatus>`](../../../stellar-colibri/src/sep1/data.rs#L182) | `None` | Declared currency lifecycle. |
| [`display_decimals: Option<u32>`](../../../stellar-colibri/src/sep1/data.rs#L184) | `None` | Suggested number of fractional digits for display. |
| [`name: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L186) | `None` | Human-readable asset name. |
| [`desc: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L188) | `None` | Description provided by the issuer. |
| [`conditions: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L190) | `None` | Conditions governing the use of the asset. |
| [`image: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L192) | `None` | URL of the asset’s image. |
| [`fixed_number: Option<Value>`](../../../stellar-colibri/src/sep1/data.rs#L194) | `None` | Declared fixed supply. |
| [`max_number: Option<Value>`](../../../stellar-colibri/src/sep1/data.rs#L196) | `None` | Declared maximum supply. |
| [`is_unlimited: Option<bool>`](../../../stellar-colibri/src/sep1/data.rs#L198) | `None` | Whether no upper supply limit is claimed. |
| [`is_asset_anchored: Option<bool>`](../../../stellar-colibri/src/sep1/data.rs#L200) | `None` | Whether the token represents an underlying asset. |
| [`anchor_asset_type: Option<AnchorAssetType>`](../../../stellar-colibri/src/sep1/data.rs#L202) | `None` | Category of collateral or underlying asset. |
| [`anchor_asset: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L204) | `None` | Identifier of the underlying asset. |
| [`attestation_of_reserve: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L206) | `None` | Reference to reserve evidence. |
| [`redemption_instructions: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L208) | `None` | Instructions for redeeming the asset. |
| [`collateral_addresses: Vec<String>`](../../../stellar-colibri/src/sep1/data.rs#L210) | `Vec::new()` | Addresses the issuer identifies as holding collateral. |
| [`collateral_address_messages: Vec<String>`](../../../stellar-colibri/src/sep1/data.rs#L212) | `Vec::new()` | Messages corresponding to collateral addresses. |
| [`collateral_address_signatures: Vec<String>`](../../../stellar-colibri/src/sep1/data.rs#L214) | `Vec::new()` | Signatures corresponding to collateral address messages. |
| [`regulated: Option<bool>`](../../../stellar-colibri/src/sep1/data.rs#L216) | `None` | Whether the issuer declares transfer restrictions. |
| [`approval_server: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L218) | `None` | Endpoint used to request transaction approval. |
| [`approval_criteria: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L220) | `None` | Explanation of the approval requirements. |
| [`toml: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L222) | `None` | Location of a separate currency description. |

## Enum CurrencyStatus

Publisher-reported lifecycle of a currency.

`pub enum CurrencyStatus` · [Source](../../../stellar-colibri/src/sep1/data.rs#L131)

| Variant and payload | Behavior |
| --- | --- |
| [`Live`](../../../stellar-colibri/src/sep1/data.rs#L133) | Available for normal use. |
| [`Dead`](../../../stellar-colibri/src/sep1/data.rs#L135) | No longer active. |
| [`Test`](../../../stellar-colibri/src/sep1/data.rs#L137) | Intended for testing. |
| [`Private`](../../../stellar-colibri/src/sep1/data.rs#L139) | Intended for restricted use. |
| [`Unknown`](../../../stellar-colibri/src/sep1/data.rs#L142) | Unrecognized status, with the source text available in the raw TOML. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/sep1/data.rs#L129) | Write the value through a Serde serializer. |

## Struct Documentation

Contact, identity and licensing declarations supplied by the publisher.

`pub struct Documentation` · [Source](../../../stellar-colibri/src/sep1/data.rs#L56)

[Default implementation](../../../stellar-colibri/src/sep1/data.rs#L54).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`org_name: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L58) | `None` | Organization’s legal name. |
| [`org_dba: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L60) | `None` | Trading name or alias. |
| [`org_url: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L62) | `None` | Public organization website. |
| [`org_logo: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L64) | `None` | URL of the publisher’s logo. |
| [`org_description: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L66) | `None` | Description supplied by the organization. |
| [`org_physical_address: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L68) | `None` | Declared postal address. |
| [`org_physical_address_attestation: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L70) | `None` | Link to documentation supporting the postal address. |
| [`org_phone_number: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L72) | `None` | Telephone contact. |
| [`org_phone_number_attestation: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L74) | `None` | Link to documentation supporting the telephone number. |
| [`org_keybase: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L76) | `None` | Organization’s Keybase account. |
| [`org_twitter: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L78) | `None` | Organization’s Twitter account. |
| [`org_github: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L80) | `None` | Organization’s GitHub account. |
| [`org_official_email: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L82) | `None` | Official email address. |
| [`org_support_email: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L84) | `None` | Email address for customer support. |
| [`org_licensing_authority: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L86) | `None` | Authority identified as the issuer of the license. |
| [`org_license_type: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L88) | `None` | Type of license held. |
| [`org_license_number: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L90) | `None` | Identifier assigned by the licensing authority. |

## Constant MAX_FILE_SIZE

Maximum size of a remote `stellar.toml` file in bytes.

`pub const MAX_FILE_SIZE: usize = _; // 102_400usize` · [Source](../../../stellar-colibri/src/sep1/mod.rs#L22)

## Function parse_error

Provide consistent diagnostics for native and application TOML parsers.

`pub fn parse_error(domain: Option<&str>, reason: &str) -> ColibriError` · [Source](../../../stellar-colibri/src/sep1/mod.rs#L67)

## Struct Principal

One principal listed in a domain’s SEP-1 file.

`pub struct Principal` · [Source](../../../stellar-colibri/src/sep1/data.rs#L95)

[Default implementation](../../../stellar-colibri/src/sep1/data.rs#L93).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`name: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L97) | `None` | Person’s declared name. |
| [`email: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L99) | `None` | Email contact. |
| [`keybase: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L101) | `None` | Keybase username. |
| [`telegram: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L103) | `None` | Telegram username. |
| [`twitter: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L105) | `None` | Twitter username. |
| [`github: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L107) | `None` | GitHub username. |
| [`id_photo_hash: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L109) | `None` | Declared digest of an identification photo. |
| [`verification_photo_hash: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L111) | `None` | Declared digest of a separate verification photo. |

## Struct Sep10Config

SEP-10 parameters extracted from the document.

`pub struct Sep10Config` · [Source](../../../stellar-colibri/src/sep1/data.rs#L227)

| Public field | Behavior |
| --- | --- |
| [`web_auth_endpoint: String`](../../../stellar-colibri/src/sep1/data.rs#L229) | Account authentication service URL. |
| [`signing_key: AccountId`](../../../stellar-colibri/src/sep1/data.rs#L231) | Domain’s parsed signing key. |
| [`network_passphrase: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L233) | Declared network passphrase, if present. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/sep1/data.rs#L225) | Write the value through a Serde serializer. |

## Struct Sep10Endpoint

Account-authentication-specific part of shared discovery.

`pub struct Sep10Endpoint` · [Source](../../../stellar-colibri/src/sep1/data.rs#L250)

| Public field | Behavior |
| --- | --- |
| [`endpoint: String`](../../../stellar-colibri/src/sep1/data.rs#L252) | SEP-10 service URL. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/sep1/data.rs#L249) | Write the value through a Serde serializer. |

## Struct Sep45Config

SEP-45 parameters extracted from the document.

`pub struct Sep45Config` · [Source](../../../stellar-colibri/src/sep1/data.rs#L238)

| Public field | Behavior |
| --- | --- |
| [`web_auth_endpoint: String`](../../../stellar-colibri/src/sep1/data.rs#L240) | Contract authentication service URL. |
| [`signing_key: AccountId`](../../../stellar-colibri/src/sep1/data.rs#L242) | Domain’s parsed signing key. |
| [`contract_id: ContractId`](../../../stellar-colibri/src/sep1/data.rs#L244) | Parsed address of the authentication contract. |
| [`network_passphrase: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L246) | Declared network passphrase, if present. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/sep1/data.rs#L236) | Write the value through a Serde serializer. |

## Struct Sep45Endpoint

Contract-authentication-specific part of shared discovery.

`pub struct Sep45Endpoint` · [Source](../../../stellar-colibri/src/sep1/data.rs#L257)

| Public field | Behavior |
| --- | --- |
| [`endpoint: String`](../../../stellar-colibri/src/sep1/data.rs#L259) | SEP-45 service URL. |
| [`contract_id: ContractId`](../../../stellar-colibri/src/sep1/data.rs#L261) | Address to which the challenge invocations must be bound. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/sep1/data.rs#L255) | Write the value through a Serde serializer. |

## Function stellar_toml_url

Return the requested domain (without trailing slashes) and the normalized URL. Schemes, paths, credentials and non-canonical numeric hosts are rejected.

`pub fn stellar_toml_url(domain: &str, allow_http: bool) -> Result<(&str, Url)>` · [Source](../../../stellar-colibri/src/sep1/domain.rs#L45)

## Struct StellarToml

Parsed SEP-1 document with typed fields, source domain and complete TOML table.

`pub struct StellarToml` · [Source](../../../stellar-colibri/src/sep1/mod.rs#L44)

| Method | Behavior |
| --- | --- |
| [`pub fn domain(&self) -> Option<&str>`](../../../stellar-colibri/src/sep1/mod.rs#L122) | Origin domain when discovered or supplied at parse time. |
| [`pub fn raw(&self) -> &Table`](../../../stellar-colibri/src/sep1/mod.rs#L126) | Borrow every TOML field including extensions unknown to the typed model. |
| [`pub fn from_string(content: &str) -> Result<Self>`](../../../stellar-colibri/src/sep1/mod.rs#L130) | Parse and validate a local document using the default HTTPS policy. |
| [`pub fn parse_with(content: &str, domain: Option<&str>, options: StellarTomlOptions) -> Result<Self>`](../../../stellar-colibri/src/sep1/mod.rs#L134) | Parse local text with an optional source domain and explicit validation policy. |
| [`pub async fn from_domain(domain: &str) -> Result<Self>`](../../../stellar-colibri/src/sep1/mod.rs#L153) | Download and validate the domain’s well-known SEP-1 document. |
| [`pub async fn fetch(domain: &str, http: &HttpClient, options: StellarTomlOptions) -> Result<Self>`](../../../stellar-colibri/src/sep1/mod.rs#L157) | Discover a domain using an existing HTTP client and custom bounds. |
| [`pub fn has_federation(&self) -> bool`](../../../stellar-colibri/src/sep1/mod.rs#L191) | Whether a nonempty federation URL is present. |
| [`pub fn has_transfer_server(&self) -> bool`](../../../stellar-colibri/src/sep1/mod.rs#L195) | Whether a SEP-6 transfer service is advertised. |
| [`pub fn has_transfer_server_sep24(&self) -> bool`](../../../stellar-colibri/src/sep1/mod.rs#L199) | Whether an interactive transfer service is advertised. |
| [`pub fn has_web_auth(&self) -> bool`](../../../stellar-colibri/src/sep1/mod.rs#L203) | Whether both an account authentication endpoint and signing key are present. |
| [`pub fn has_web_auth_for_contracts(&self) -> bool`](../../../stellar-colibri/src/sep1/mod.rs#L207) | Whether the service, key and WebAuth contract fields are present. |
| [`pub fn sep10_config(&self) -> Option<Sep10Config>`](../../../stellar-colibri/src/sep1/mod.rs#L213) | Extract the account endpoint and parsed signing key when configured. |
| [`pub fn sep45_config(&self) -> Option<Sep45Config>`](../../../stellar-colibri/src/sep1/mod.rs#L221) | Extract the contract endpoint, parsed signing key and contract address. |
| [`pub fn web_auth_config(&self) -> Option<WebAuthDiscoveryConfig>`](../../../stellar-colibri/src/sep1/mod.rs#L231) | Require an origin domain and signing identity with at least one enabled WebAuth protocol. |
| [`pub fn find_currency(&self, code: &str, issuer: Option<&str>) -> Option<&Currency>`](../../../stellar-colibri/src/sep1/mod.rs#L251) | Find the first matching currency code, optionally narrowing by issuer. |
| [`pub fn find_currencies_by_template<'a>(&'a self, pattern: &'a str) -> impl Iterator<Item = &'a Currency>`](../../../stellar-colibri/src/sep1/mod.rs#L257) | Iterate assets declaring exactly the requested code template. |
| [`pub fn currencies_by_status(&self, status: CurrencyStatus) -> impl Iterator<Item = &Currency>`](../../../stellar-colibri/src/sep1/mod.rs#L266) | Iterate currencies with the selected lifecycle status. |
| [`pub fn validate(&self, allow_http: bool) -> Result<()>`](../../../stellar-colibri/src/sep1/validation.rs#L56) | Validate service URLs and documented field constraints under an explicit HTTP policy. |

| Trait implementation | Behavior |
| --- | --- |
| `FromStr` · [`fn from_str(text: &str) -> Result<Self>`](../../../stellar-colibri/src/sep1/mod.rs#L57) | Parse text using `str::parse` and handle the associated error. |

**Conversions and other implementations**

- [`impl Deref for StellarToml`](../../../stellar-colibri/src/sep1/mod.rs#L49)

## Struct StellarTomlData

Typed description of a domain’s SEP-1 services, organization and assets.

`pub struct StellarTomlData` · [Source](../../../stellar-colibri/src/sep1/data.rs#L9)

[Default implementation](../../../stellar-colibri/src/sep1/data.rs#L7).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`version: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L11) | `None` | Declared format version. |
| [`network_passphrase: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L13) | `None` | Passphrase of the Stellar network used by this domain. |
| [`federation_server: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L15) | `None` | Address lookup endpoint for federated names. |
| [`auth_server: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L17) | `None` | Legacy authorization service endpoint. |
| [`transfer_server: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L19) | `None` | SEP-6 deposit and withdrawal server. |
| [`transfer_server_sep24: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L22) | `None` | SEP-24 interactive transfer service. |
| [`kyc_server: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L24) | `None` | Identity and customer information service. |
| [`web_auth_endpoint: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L26) | `None` | SEP-10 authentication endpoint for native accounts. |
| [`web_auth_for_contracts_endpoint: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L28) | `None` | SEP-45 authentication endpoint for contract accounts. |
| [`web_auth_contract_id: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L30) | `None` | Address of the WebAuth contract used for SEP-45. |
| [`signing_key: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L32) | `None` | Public key used to verify the domain’s authentication challenges. |
| [`horizon_url: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L34) | `None` | Advertised Horizon endpoint. |
| [`accounts: Vec<String>`](../../../stellar-colibri/src/sep1/data.rs#L36) | `Vec::new()` | Stellar account addresses associated with this organization. |
| [`uri_request_signing_key: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L38) | `None` | Public key for verifying signed Stellar URI requests. |
| [`direct_payment_server: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L40) | `None` | Direct payment service endpoint. |
| [`anchor_quote_server: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L42) | `None` | Endpoint for requesting asset exchange quotes. |
| [`documentation: Option<Documentation>`](../../../stellar-colibri/src/sep1/data.rs#L44) | `None` | Information about the organization publishing the file. |
| [`principals: Vec<Principal>`](../../../stellar-colibri/src/sep1/data.rs#L46) | `Vec::new()` | People declared by this organization. |
| [`currencies: Vec<Currency>`](../../../stellar-colibri/src/sep1/data.rs#L48) | `Vec::new()` | Currency and asset descriptions in publication order. |
| [`validators: Vec<Validator>`](../../../stellar-colibri/src/sep1/data.rs#L50) | `Vec::new()` | Advertised Stellar validator nodes. |

## Struct StellarTomlOptions

Validation and network policies for issuer discovery.

`pub struct StellarTomlOptions` · [Source](../../../stellar-colibri/src/sep1/mod.rs#L25)

[Default implementation](../../../stellar-colibri/src/sep1/mod.rs#L33).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`timeout: Duration`](../../../stellar-colibri/src/sep1/mod.rs#L27) | `Duration::from_secs(10)` | Maximum duration of the download. Defaults to ten seconds. |
| [`allow_http: bool`](../../../stellar-colibri/src/sep1/mod.rs#L29) | `false` | Allow plain HTTP for test services. Disabled by default. |
| [`validate: bool`](../../../stellar-colibri/src/sep1/mod.rs#L31) | `true` | Validate the parsed configuration. Enabled by default. |

## Struct Validator

Network validator and its advertised history service.

`pub struct Validator` · [Source](../../../stellar-colibri/src/sep1/data.rs#L116)

[Default implementation](../../../stellar-colibri/src/sep1/data.rs#L114).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`alias: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L118) | `None` | Short validator identifier. |
| [`display_name: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L120) | `None` | Descriptive name for display. |
| [`public_key: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L122) | `None` | Validator’s signing public key. |
| [`host: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L124) | `None` | Network address of the validator. |
| [`history: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L126) | `None` | Location of its history archive. |

## Struct WebAuthDiscoveryConfig

Shared identity and enabled protocols for the WebAuth client.

`pub struct WebAuthDiscoveryConfig` · [Source](../../../stellar-colibri/src/sep1/data.rs#L266)

| Public field | Behavior |
| --- | --- |
| [`home_domain: String`](../../../stellar-colibri/src/sep1/data.rs#L268) | Home domain from which the file was discovered. |
| [`signing_key: AccountId`](../../../stellar-colibri/src/sep1/data.rs#L270) | Parsed public signing key shared by both protocols. |
| [`network_passphrase: Option<String>`](../../../stellar-colibri/src/sep1/data.rs#L272) | Optional network identity advertised by the domain. |
| [`sep10: Option<Sep10Endpoint>`](../../../stellar-colibri/src/sep1/data.rs#L274) | Account authentication endpoint, if present. |
| [`sep45: Option<Sep45Endpoint>`](../../../stellar-colibri/src/sep1/data.rs#L276) | Contract authentication endpoint and contract, if present. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/sep1/data.rs#L264) | Write the value through a Serde serializer. |
