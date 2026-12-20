# stellar_colibri::account

[API reference](../README.md) · [Accounts, addresses and muxed recipients](../../guides/accounts.md)

Native Stellar accounts with optional keypair ownership.

## On this page

**Struct** [`NativeAccount`](#struct-nativeaccount)

**Trait** [`Account`](#trait-account)

## Trait Account

An account view that supplies both identity and native ledger keys. Custom account backends can retain their own address representation.

`pub trait Account` · [Source](../../../stellar-colibri/src/account.rs#L108)

| Associated item | Behavior |
| --- | --- |
| [`type Address`](../../../stellar-colibri/src/account.rs#L110) | Address type the account exposes to a caller. |

| Method | Behavior |
| --- | --- |
| [`fn address(&self) -> &Self::Address`](../../../stellar-colibri/src/account.rs#L113) | Borrow the account identity without requiring a signer. |
| [`fn account_key(&self) -> LedgerKey`](../../../stellar-colibri/src/account.rs#L115) | Ledger key for the account itself. |
| [`fn trustline_key(&self, asset: TrustLineAsset) -> LedgerKey`](../../../stellar-colibri/src/account.rs#L117) | Ledger key for this account’s holding of the given asset. |

**Available implementations**

- [`impl Account for NativeAccount`](../../../stellar-colibri/src/account.rs#L119)

## Struct NativeAccount

A Stellar account ID with an optional shared signer for its master key.

`pub struct NativeAccount` · [Source](../../../stellar-colibri/src/account.rs#L13)

| Method | Behavior |
| --- | --- |
| [`pub fn new(id: AccountId) -> Self`](../../../stellar-colibri/src/account.rs#L19) | Track a public account without a signing capability. |
| [`pub fn from_address(address: &str) -> Result<Self>`](../../../stellar-colibri/src/account.rs#L23) | Check the G-address shape before decoding the public key. |
| [`pub fn from_public_key(address: &str) -> Result<Self>`](../../../stellar-colibri/src/account.rs#L30) | Decode a Stellar public key and return a read-only account. |
| [`pub fn from_master_signer(signer: impl KeypairSigner + 'static) -> Result<Self>`](../../../stellar-colibri/src/account.rs#L37) | Ask the signer for its account and retain it for subsequent transactions. |
| [`pub fn with_master_signer(self, signer: impl KeypairSigner + 'static) -> Self`](../../../stellar-colibri/src/account.rs#L45) | Attach an application-provided signer without changing or verifying the account ID. |
| [`pub fn address(&self) -> &AccountId`](../../../stellar-colibri/src/account.rs#L50) | Borrow the base account identifier, including when using muxed destinations. |
| [`pub fn shared_signer(&self) -> Result<Arc<dyn KeypairSigner>>`](../../../stellar-colibri/src/account.rs#L54) | Clone the signer handle, or return `ACC_NAT_004` for a read-only account. |
| [`pub fn signer(&self) -> Result<&dyn KeypairSigner>`](../../../stellar-colibri/src/account.rs#L60) | Borrow the master signer, or return `ACC_NAT_004` if none was supplied. |
| [`pub fn muxed_address(&self, id: u64) -> MuxedAccount`](../../../stellar-colibri/src/account.rs#L67) | Pair this public key with an unsigned 64-bit destination ID for a classic operation. |
| [`pub fn muxed_sc_address(&self, id: u64) -> ScAddress`](../../../stellar-colibri/src/account.rs#L72) | Muxed destination for token calls that accept a contract MuxedAddress. It has the same StrKey as `muxed_address` and a distinct XDR union. |
| [`pub fn parse_muxed_address(&self, id: &str) -> Result<MuxedAccount>`](../../../stellar-colibri/src/account.rs#L80) | Parse a decimal destination ID and construct the corresponding M address. |
| [`pub fn account_key(&self) -> LedgerKey`](../../../stellar-colibri/src/account.rs#L88) | Construct the key for reading this account through `LedgerEntries`. |
| [`pub fn trustline_key(&self, asset: TrustLineAsset) -> LedgerKey`](../../../stellar-colibri/src/account.rs#L94) | Construct a trustline key for an issued asset or pool share. |

**Conversions and other implementations**

- [`impl Account for NativeAccount`](../../../stellar-colibri/src/account.rs#L119)
- [`impl From<LocalSigner> for NativeAccount`](../../../stellar-colibri/src/account.rs#L101)
