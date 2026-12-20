//! Typed views of the issuer's stellar.toml. Unknown keys and future values
//! are retained in [`super::StellarToml::raw`].
use crate::{AccountId, ContractId};
use serde::{Deserialize, Serialize};

/// Typed description of a domain’s SEP-1 services, organization and assets.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE", default)]
pub struct StellarTomlData {
    /// Declared format version.
    pub version: Option<String>,
    /// Passphrase of the Stellar network used by this domain.
    pub network_passphrase: Option<String>,
    /// Address lookup endpoint for federated names.
    pub federation_server: Option<String>,
    /// Legacy authorization service endpoint.
    pub auth_server: Option<String>,
    /// SEP-6 deposit and withdrawal server.
    pub transfer_server: Option<String>,
    /// SEP-24 interactive transfer service.
    #[serde(rename = "TRANSFER_SERVER_SEP0024")]
    pub transfer_server_sep24: Option<String>,
    /// Identity and customer information service.
    pub kyc_server: Option<String>,
    /// SEP-10 authentication endpoint for native accounts.
    pub web_auth_endpoint: Option<String>,
    /// SEP-45 authentication endpoint for contract accounts.
    pub web_auth_for_contracts_endpoint: Option<String>,
    /// Address of the WebAuth contract used for SEP-45.
    pub web_auth_contract_id: Option<String>,
    /// Public key used to verify the domain’s authentication challenges.
    pub signing_key: Option<String>,
    /// Advertised Horizon endpoint.
    pub horizon_url: Option<String>,
    /// Stellar account addresses associated with this organization.
    pub accounts: Vec<String>,
    /// Public key for verifying signed Stellar URI requests.
    pub uri_request_signing_key: Option<String>,
    /// Direct payment service endpoint.
    pub direct_payment_server: Option<String>,
    /// Endpoint for requesting asset exchange quotes.
    pub anchor_quote_server: Option<String>,
    /// Information about the organization publishing the file.
    pub documentation: Option<Documentation>,
    /// People declared by this organization.
    pub principals: Vec<Principal>,
    /// Currency and asset descriptions in publication order.
    pub currencies: Vec<Currency>,
    /// Advertised Stellar validator nodes.
    pub validators: Vec<Validator>,
}

/// Contact, identity and licensing declarations supplied by the publisher.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE", default)]
pub struct Documentation {
    /// Organization’s legal name.
    pub org_name: Option<String>,
    /// Trading name or alias.
    pub org_dba: Option<String>,
    /// Public organization website.
    pub org_url: Option<String>,
    /// URL of the publisher’s logo.
    pub org_logo: Option<String>,
    /// Description supplied by the organization.
    pub org_description: Option<String>,
    /// Declared postal address.
    pub org_physical_address: Option<String>,
    /// Link to documentation supporting the postal address.
    pub org_physical_address_attestation: Option<String>,
    /// Telephone contact.
    pub org_phone_number: Option<String>,
    /// Link to documentation supporting the telephone number.
    pub org_phone_number_attestation: Option<String>,
    /// Organization’s Keybase account.
    pub org_keybase: Option<String>,
    /// Organization’s Twitter account.
    pub org_twitter: Option<String>,
    /// Organization’s GitHub account.
    pub org_github: Option<String>,
    /// Official email address.
    pub org_official_email: Option<String>,
    /// Email address for customer support.
    pub org_support_email: Option<String>,
    /// Authority identified as the issuer of the license.
    pub org_licensing_authority: Option<String>,
    /// Type of license held.
    pub org_license_type: Option<String>,
    /// Identifier assigned by the licensing authority.
    pub org_license_number: Option<String>,
}
/// One principal listed in a domain’s SEP-1 file.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Principal {
    /// Person’s declared name.
    pub name: Option<String>,
    /// Email contact.
    pub email: Option<String>,
    /// Keybase username.
    pub keybase: Option<String>,
    /// Telegram username.
    pub telegram: Option<String>,
    /// Twitter username.
    pub twitter: Option<String>,
    /// GitHub username.
    pub github: Option<String>,
    /// Declared digest of an identification photo.
    pub id_photo_hash: Option<String>,
    /// Declared digest of a separate verification photo.
    pub verification_photo_hash: Option<String>,
}
/// Network validator and its advertised history service.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE", default)]
pub struct Validator {
    /// Short validator identifier.
    pub alias: Option<String>,
    /// Descriptive name for display.
    pub display_name: Option<String>,
    /// Validator’s signing public key.
    pub public_key: Option<String>,
    /// Network address of the validator.
    pub host: Option<String>,
    /// Location of its history archive.
    pub history: Option<String>,
}
/// Publisher-reported lifecycle of a currency.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CurrencyStatus {
    /// Available for normal use.
    Live,
    /// No longer active.
    Dead,
    /// Intended for testing.
    Test,
    /// Intended for restricted use.
    Private,
    /// Unrecognized status, with the source text available in the raw TOML.
    #[serde(other)]
    Unknown,
}
/// Category of the underlying asset represented by an anchored currency.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AnchorAssetType {
    /// Government-issued currency.
    Fiat,
    /// Cryptocurrency.
    Crypto,
    /// Non-fungible token.
    Nft,
    /// Equity security.
    Stock,
    /// Debt instrument.
    Bond,
    /// Physical commodity.
    Commodity,
    /// Real property.
    RealEstate,
    /// Publisher explicitly selected the other category.
    Other,
    /// Category unrecognized by this version of the parser.
    #[serde(other)]
    Unknown,
}
/// One currency declaration, possibly describing an asset family or pointing to another
/// file.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Currency {
    /// Specific asset code.
    pub code: Option<String>,
    /// Issuing account address.
    pub issuer: Option<String>,
    /// Associated contract address.
    pub contract: Option<String>,
    /// Pattern describing a family of related asset codes.
    pub code_template: Option<String>,
    /// Declared currency lifecycle.
    pub status: Option<CurrencyStatus>,
    /// Suggested number of fractional digits for display.
    pub display_decimals: Option<u32>,
    /// Human-readable asset name.
    pub name: Option<String>,
    /// Description provided by the issuer.
    pub desc: Option<String>,
    /// Conditions governing the use of the asset.
    pub conditions: Option<String>,
    /// URL of the asset’s image.
    pub image: Option<String>,
    /// Declared fixed supply.
    pub fixed_number: Option<toml::Value>,
    /// Declared maximum supply.
    pub max_number: Option<toml::Value>,
    /// Whether no upper supply limit is claimed.
    pub is_unlimited: Option<bool>,
    /// Whether the token represents an underlying asset.
    pub is_asset_anchored: Option<bool>,
    /// Category of collateral or underlying asset.
    pub anchor_asset_type: Option<AnchorAssetType>,
    /// Identifier of the underlying asset.
    pub anchor_asset: Option<String>,
    /// Reference to reserve evidence.
    pub attestation_of_reserve: Option<String>,
    /// Instructions for redeeming the asset.
    pub redemption_instructions: Option<String>,
    /// Addresses the issuer identifies as holding collateral.
    pub collateral_addresses: Vec<String>,
    /// Messages corresponding to collateral addresses.
    pub collateral_address_messages: Vec<String>,
    /// Signatures corresponding to collateral address messages.
    pub collateral_address_signatures: Vec<String>,
    /// Whether the issuer declares transfer restrictions.
    pub regulated: Option<bool>,
    /// Endpoint used to request transaction approval.
    pub approval_server: Option<String>,
    /// Explanation of the approval requirements.
    pub approval_criteria: Option<String>,
    /// Location of a separate currency description.
    pub toml: Option<String>,
}
/// SEP-10 parameters extracted from the document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sep10Config {
    /// Account authentication service URL.
    pub web_auth_endpoint: String,
    /// Domain’s parsed signing key.
    pub signing_key: AccountId,
    /// Declared network passphrase, if present.
    pub network_passphrase: Option<String>,
}
/// SEP-45 parameters extracted from the document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sep45Config {
    /// Contract authentication service URL.
    pub web_auth_endpoint: String,
    /// Domain’s parsed signing key.
    pub signing_key: AccountId,
    /// Parsed address of the authentication contract.
    pub contract_id: ContractId,
    /// Declared network passphrase, if present.
    pub network_passphrase: Option<String>,
}
/// Account-authentication-specific part of shared discovery.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sep10Endpoint {
    /// SEP-10 service URL.
    pub endpoint: String,
}
/// Contract-authentication-specific part of shared discovery.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sep45Endpoint {
    /// SEP-45 service URL.
    pub endpoint: String,
    /// Address to which the challenge invocations must be bound.
    pub contract_id: ContractId,
}
/// Shared identity and enabled protocols for the WebAuth client.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebAuthDiscoveryConfig {
    /// Home domain from which the file was discovered.
    pub home_domain: String,
    /// Parsed public signing key shared by both protocols.
    pub signing_key: AccountId,
    /// Optional network identity advertised by the domain.
    pub network_passphrase: Option<String>,
    /// Account authentication endpoint, if present.
    pub sep10: Option<Sep10Endpoint>,
    /// Contract authentication endpoint and contract, if present.
    pub sep45: Option<Sep45Endpoint>,
}
