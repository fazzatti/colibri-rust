# stellar_colibri::event::sac

[API reference](../README.md) · [Filter events and decode their payloads](../../guides/events.md)

Typed Stellar Asset Contract events including their final asset topic.

## On this page

**Type alias** [`ApproveEvent`](#type-alias-approveevent) · [`BurnEvent`](#type-alias-burnevent) · [`ClawbackEvent`](#type-alias-clawbackevent) · [`MintEvent`](#type-alias-mintevent) · [`SetAdminEvent`](#type-alias-setadminevent) · [`SetAuthorizedEvent`](#type-alias-setauthorizedevent) · [`TransferEvent`](#type-alias-transferevent)

## Type alias ApproveEvent

Allowance event carrying the classic asset name.

`pub type ApproveEvent = Sac<Approve>;` · [Source](../../../stellar-colibri/src/event/standards.rs#L28)

## Type alias BurnEvent

Burn event carrying the classic asset name.

`pub type BurnEvent = Sac<Burn>;` · [Source](../../../stellar-colibri/src/event/standards.rs#L30)

## Type alias ClawbackEvent

Clawback event carrying the classic asset name.

`pub type ClawbackEvent = Sac<Clawback>;` · [Source](../../../stellar-colibri/src/event/standards.rs#L32)

## Type alias MintEvent

Mint event carrying the classic asset name.

`pub type MintEvent = Sac<Mint>;` · [Source](../../../stellar-colibri/src/event/standards.rs#L36)

## Type alias SetAdminEvent

Change of administrator for the asset contract.

`pub type SetAdminEvent = Sac<SetAdmin>;` · [Source](../../../stellar-colibri/src/event/standards.rs#L38)

## Type alias SetAuthorizedEvent

Change to a holder’s authorization.

`pub type SetAuthorizedEvent = Sac<SetAuthorized>;` · [Source](../../../stellar-colibri/src/event/standards.rs#L40)

## Type alias TransferEvent

Transfer event carrying the classic asset name.

`pub type TransferEvent = Sac<Transfer>;` · [Source](../../../stellar-colibri/src/event/standards.rs#L34)
