# Work with Stellar offers

The Stellar decentralized exchange stores offers with integer numerator and denominator prices. Which asset is the base matters. A seller quotes a minimum amount received per unit sold. A buyer specifies a maximum cost per unit bought.

## Compare exact prices offline

Open [prices.rs](prices.rs). From the `examples` directory, run

```sh
cargo run --locked --bin prices
```

The lesson represents 1.25 as a ratio, expresses another price in asset terms, inverts it and compares the two without floating-point arithmetic.

## Place and cancel a sell offer

Use Testnet or [Stellar Quickstart](../stellar-quickstart/README.md). This lesson creates a new issued asset so the order has no existing counterparty.

Open [sell-offer.rs](sell-offer.rs). From the `examples` directory, run

```sh
cargo run --locked --bin sell-offer
```

Inspect the new offer ID, outstanding amount and stored price. The example then submits a cancellation.

## Place and cancel a buy offer

This independent scenario also provisions an issuer and trader on the selected test network.

Open [buy-offer.rs](buy-offer.rs). From the `examples` directory, run

```sh
cargo run --locked --bin buy-offer
```

The transaction creates a buy offer and the second transaction cancels its returned ID. Follow the argument order in the source to see how the buying amount differs from the paying amount.

When trading an existing pair, an offer may cross immediately. Inspect the returned effect before assuming a resting offer exists.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
