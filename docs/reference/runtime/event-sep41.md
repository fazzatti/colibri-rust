# stellar_colibri::event::sep41

[API reference](../README.md) · [Filter events and decode their payloads](../../guides/events.md)

Typed SEP-41 events with support for application extensions.

## On this page

**Type alias** [`ApproveEvent`](#type-alias-approveevent) · [`BurnEvent`](#type-alias-burnevent) · [`ClawbackEvent`](#type-alias-clawbackevent) · [`MintEvent`](#type-alias-mintevent) · [`TransferEvent`](#type-alias-transferevent)

**Constant** [`VERSION`](#constant-version)

## Type alias ApproveEvent

Allowance set by a token owner.

`pub type ApproveEvent = Sep41<Approve>;` · [Source](../../../stellar-colibri/src/event/standards.rs#L15)

## Type alias BurnEvent

Units destroyed by or for a holder.

`pub type BurnEvent = Sep41<Burn>;` · [Source](../../../stellar-colibri/src/event/standards.rs#L17)

## Type alias ClawbackEvent

Units reclaimed from a holder.

`pub type ClawbackEvent = Sep41<Clawback>;` · [Source](../../../stellar-colibri/src/event/standards.rs#L19)

## Type alias MintEvent

Newly issued tokens, possibly with a destination identifier.

`pub type MintEvent = Sep41<Mint>;` · [Source](../../../stellar-colibri/src/event/standards.rs#L23)

## Type alias TransferEvent

Token transfer with optional destination identifier.

`pub type TransferEvent = Sep41<Transfer>;` · [Source](../../../stellar-colibri/src/event/standards.rs#L21)

## Constant VERSION

SEP-41 revision used by the event schemas.

`pub const VERSION: &str = "0.5.2";` · [Source](../../../stellar-colibri/src/event/standards.rs#L13)
