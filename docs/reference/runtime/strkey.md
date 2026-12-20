# stellar_colibri::strkey

[API reference](../README.md) · [Accounts, addresses and muxed recipients](../../guides/accounts.md)

Stellar addresses, signer identities and checksum-aware StrKey validation. Use `StrKeyType::matches` for a quick shape test and `StrKeyType::validate` for full validation. For a known address category, parse the typed ID directly. Secret seeds have a separate zeroizing representation and require an explicit `as_unredacted()` call to format.

## On this page

**Enum** [`StrKeyType`](#enum-strkeytype)

**Function** [`account_id`](#function-account_id) · [`muxed_account`](#function-muxed_account) · [`muxed_to_base`](#function-muxed_to_base) · [`parse_account_id`](#function-parse_account_id) · [`parse_muxed_account`](#function-parse_muxed_account) · [`public_key`](#function-public_key)

**Import** [`AccountId`](#import-accountid) · [`Address`](#import-address) · [`ClaimableBalanceId`](#import-claimablebalanceid) · [`ContractId`](#import-contractid) · [`Ed25519PublicKey`](#import-ed25519publickey) · [`LiquidityPoolId`](#import-liquiditypoolid) · [`MuxedAccount`](#import-muxedaccount) · [`MuxedAddress`](#import-muxedaddress) · [`PreAuthTx`](#import-preauthtx) · [`SecretSeed`](#import-secretseed) · [`Sha256Hash`](#import-sha256hash) · [`SignedPayload`](#import-signedpayload) · [`SignerKey`](#import-signerkey) · [`StrKey`](#import-strkey)

## Function account_id

Construct a base account ID from the raw Ed25519 verification key.

`pub fn account_id(bytes: [u8; 32]) -> AccountId` · [Source](../../../stellar-colibri/src/strkey.rs#L99)

## Import AccountId

An Ed25519 account ID in XDR. Use this for an unmuxed account key. Imported from `xdr::AccountId`. [Import](../../../stellar-colibri/src/strkey.rs#L20)

## Import Address

Soroban account or contract address in XDR. Check its discriminant before extracting an ID. Imported from `xdr::ScAddress`. [Import](../../../stellar-colibri/src/strkey.rs#L21)

## Import ClaimableBalanceId

Tagged ledger identifier for a claimable balance. Imported from `xdr::ClaimableBalanceId`. [Import](../../../stellar-colibri/src/strkey.rs#L20)

## Import ContractId

A 32-byte contract identity. A code hash identifies different data. Imported from `xdr::ContractId`. [Import](../../../stellar-colibri/src/strkey.rs#L20)

## Import Ed25519PublicKey

Text codec for the public key of an ordinary Stellar account. Imported from `stellar_strkey::ed25519::PublicKey`. [Import](../../../stellar-colibri/src/strkey.rs#L15)

## Import LiquidityPoolId

Protocol pool identifier used by ledger keys and pool operations. Imported from `xdr::PoolId`. [Import](../../../stellar-colibri/src/strkey.rs#L20)

## Function muxed_account

Preserve all 64 bits of the muxed ID, including zero.

`pub fn muxed_account(account: &AccountId, id: u64) -> MuxedAccount` · [Source](../../../stellar-colibri/src/strkey.rs#L111)

## Function muxed_to_base

Read the G address of an M address. A decoded muxed account always contains the base account in Rust, with no additional lookup.

`pub fn muxed_to_base(value: &str) -> Result<AccountId>` · [Source](../../../stellar-colibri/src/strkey.rs#L120)

## Import MuxedAccount

Transaction source or destination that can carry a routing ID. Imported from `xdr::MuxedAccount`. [Import](../../../stellar-colibri/src/strkey.rs#L20)

## Import MuxedAddress

Text encoding of an Ed25519 key and a 64-bit routing ID. Imported from `stellar_strkey::ed25519::MuxedAccount`. [Import](../../../stellar-colibri/src/strkey.rs#L15)

## Function parse_account_id

Decode account ID XDR, including the discriminant.

`pub fn parse_account_id(bytes: &[u8]) -> Result<AccountId>` · [Source](../../../stellar-colibri/src/strkey.rs#L130)

## Function parse_muxed_account

Decode a muxed account from XDR and preserve diagnostic information on failure.

`pub fn parse_muxed_account(bytes: &[u8]) -> Result<MuxedAccount>` · [Source](../../../stellar-colibri/src/strkey.rs#L134)

## Import PreAuthTx

Encoded hash of the exact transaction preauthorized by an account. Imported from `stellar_strkey::PreAuthTx`. [Import](../../../stellar-colibri/src/strkey.rs#L13)

## Function public_key

Extract the 32 raw Ed25519 public-key bytes.

`pub const fn public_key(account: &AccountId) -> [u8; 32]` · [Source](../../../stellar-colibri/src/strkey.rs#L104)

## Import SecretSeed

Secret Ed25519 seed encoding. Keep it out of client logs and responses. Imported from `stellar_strkey::ed25519::PrivateKey`. [Import](../../../stellar-colibri/src/strkey.rs#L15)

## Import Sha256Hash

Encoded HashX signer identity. Supply the preimage separately when signing. Imported from `stellar_strkey::HashX`. [Import](../../../stellar-colibri/src/strkey.rs#L13)

## Import SignedPayload

Encoded signer identity carrying a public key and a payload. Imported from `stellar_strkey::ed25519::SignedPayload`. [Import](../../../stellar-colibri/src/strkey.rs#L16)

## Import SignerKey

XDR union of signer identities used in account thresholds. Imported from `xdr::SignerKey`. [Import](../../../stellar-colibri/src/strkey.rs#L21)

## Import StrKey

Parse the encoded key and match the resulting address or signer variant. Imported from `stellar_strkey::Strkey`. [Import](../../../stellar-colibri/src/strkey.rs#L13)

## Enum StrKeyType

Nine StrKey families in the Colibri compatibility surface.

`pub enum StrKeyType` · [Source](../../../stellar-colibri/src/strkey.rs#L26)

| Variant and payload | Behavior |
| --- | --- |
| [`PublicKey`](../../../stellar-colibri/src/strkey.rs#L28) | G address for an Ed25519 public key. |
| [`SecretSeed`](../../../stellar-colibri/src/strkey.rs#L30) | S seed for an Ed25519 key. Keep it private. |
| [`MuxedAddress`](../../../stellar-colibri/src/strkey.rs#L32) | M address containing a public key and a 64-bit destination ID. |
| [`PreAuthTx`](../../../stellar-colibri/src/strkey.rs#L34) | T signer bound to a transaction hash. |
| [`Sha256Hash`](../../../stellar-colibri/src/strkey.rs#L36) | X signer identified by the digest of its preimage. |
| [`SignedPayload`](../../../stellar-colibri/src/strkey.rs#L38) | P signer containing a public key and an additional payload. |
| [`Contract`](../../../stellar-colibri/src/strkey.rs#L40) | C address of a contract. |
| [`LiquidityPool`](../../../stellar-colibri/src/strkey.rs#L42) | L identifier for a liquidity pool. |
| [`ClaimableBalance`](../../../stellar-colibri/src/strkey.rs#L44) | B identifier for a claimable balance. |

| Method | Behavior |
| --- | --- |
| [`pub fn detect(value: &str) -> Option<Self>`](../../../stellar-colibri/src/strkey.rs#L60) | Look up the first character only, even in a truncated value. |
| [`pub const fn prefix(self) -> char`](../../../stellar-colibri/src/strkey.rs#L65) | First character of an encoded address of this type. |
| [`pub const fn name(self) -> &'static str`](../../../stellar-colibri/src/strkey.rs#L69) | Colibri’s portable name for this StrKey variant. |
| [`pub fn matches(self, value: &str) -> bool`](../../../stellar-colibri/src/strkey.rs#L74) | Check the prefix, alphabet and encoded length only. Use `validate` to check integrity. |
| [`pub fn validate(self, value: &str) -> bool`](../../../stellar-colibri/src/strkey.rs#L86) | Also verify the version byte, checksum, length prefix and canonical padding. |
