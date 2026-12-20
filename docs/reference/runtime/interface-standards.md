# stellar_colibri::interface::standards

[API reference](../README.md) · [Deploy code and inspect an interface](../../guides/deploy.md)

Versioned interface definitions. `latest()` refers to the pinned reference corpus. Select `version("0.3.0")` for an explicit historical target.

## On this page

**Struct** [`Catalog`](#struct-catalog) · [`Sep57Catalog`](#struct-sep57catalog) · [`Sep57Interfaces`](#struct-sep57interfaces) · [`Sep57Minimum`](#struct-sep57minimum)

**Static** [`SEP40`](#static-sep40) · [`SEP41`](#static-sep41) · [`SEP44`](#static-sep44) · [`SEP50`](#static-sep50) · [`SEP56`](#static-sep56) · [`SEP57`](#static-sep57)

## Struct Catalog

Available interface revisions for one SEP.

`pub struct Catalog` · [Source](../../../stellar-colibri/src/interface/standards/mod.rs#L12)

| Method | Behavior |
| --- | --- |
| [`pub fn latest(&self) -> &StandardProvider`](../../../stellar-colibri/src/interface/standards/mod.rs#L27) | Most recent revision included in this catalog. |
| [`pub fn version(&self, v: &str) -> Option<&StandardProvider>`](../../../stellar-colibri/src/interface/standards/mod.rs#L31) | Look up an exact version string. |
| [`pub fn versions(&self) -> impl Iterator<Item = &StandardProvider>`](../../../stellar-colibri/src/interface/standards/mod.rs#L35) | Iterate every available provider in catalog key order. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/interface/standards/mod.rs#L11) | Write the value through a Serde serializer. |

## Static SEP40

SEP-40 price feed interface.

`pub static SEP40: LazyLock<Catalog>` · [Source](../../../stellar-colibri/src/interface/standards/mod.rs#L44)

## Static SEP41

SEP-41 token standard across its supported revisions.

`pub static SEP41: LazyLock<Catalog>` · [Source](../../../stellar-colibri/src/interface/standards/mod.rs#L130)

## Static SEP44

SEP-44 token memo extension.

`pub static SEP44: LazyLock<Catalog>` · [Source](../../../stellar-colibri/src/interface/standards/mod.rs#L141)

## Static SEP50

SEP-50 non-fungible token interface.

`pub static SEP50: LazyLock<Catalog>` · [Source](../../../stellar-colibri/src/interface/standards/mod.rs#L159)

## Static SEP56

SEP-56 tokenized vault interface.

`pub static SEP56: LazyLock<Catalog>` · [Source](../../../stellar-colibri/src/interface/standards/mod.rs#L207)

## Static SEP57

SEP-57 real-world asset token and associated service interfaces.

`pub static SEP57: LazyLock<Sep57Catalog>` · [Source](../../../stellar-colibri/src/interface/standards/sep57.rs#L48)

## Struct Sep57Catalog

SEP-57 reference and minimum interfaces. The default catalog selects the real-world asset token.

`pub struct Sep57Catalog` · [Source](../../../stellar-colibri/src/interface/standards/sep57.rs#L32)

| Public field | Behavior |
| --- | --- |
| [`reference: Sep57Interfaces`](../../../stellar-colibri/src/interface/standards/sep57.rs#L34) | Full reference interfaces. |
| [`minimum: Sep57Minimum`](../../../stellar-colibri/src/interface/standards/sep57.rs#L36) | Minimum service requirements. |

**Conversions and other implementations**

- [`impl Deref for Sep57Catalog`](../../../stellar-colibri/src/interface/standards/sep57.rs#L38)

## Struct Sep57Interfaces

Reference interfaces for the components of a SEP-57 deployment.

`pub struct Sep57Interfaces` · [Source](../../../stellar-colibri/src/interface/standards/sep57.rs#L5)

| Public field | Behavior |
| --- | --- |
| [`rwa_token: Catalog`](../../../stellar-colibri/src/interface/standards/sep57.rs#L7) | Real-world asset token interface. |
| [`identity_verifier: Catalog`](../../../stellar-colibri/src/interface/standards/sep57.rs#L9) | Identity verification service. |
| [`compliance: Catalog`](../../../stellar-colibri/src/interface/standards/sep57.rs#L11) | Transfer and compliance checks. |
| [`claim_topics_and_issuers: Catalog`](../../../stellar-colibri/src/interface/standards/sep57.rs#L13) | Registry of claim topics and trusted issuers. |
| [`identity_registry_storage: Catalog`](../../../stellar-colibri/src/interface/standards/sep57.rs#L15) | Storage interface for registered identities. |
| [`identity_claims: Catalog`](../../../stellar-colibri/src/interface/standards/sep57.rs#L17) | Claims attached to an identity. |
| [`claim_issuer: Catalog`](../../../stellar-colibri/src/interface/standards/sep57.rs#L19) | Issuance and validation of claims. |

## Struct Sep57Minimum

Minimum required service interfaces specified by SEP-57.

`pub struct Sep57Minimum` · [Source](../../../stellar-colibri/src/interface/standards/sep57.rs#L23)

| Public field | Behavior |
| --- | --- |
| [`identity_verifier: Catalog`](../../../stellar-colibri/src/interface/standards/sep57.rs#L25) | Required identity-verification subset. |
| [`compliance: Catalog`](../../../stellar-colibri/src/interface/standards/sep57.rs#L27) | Required compliance subset. |
