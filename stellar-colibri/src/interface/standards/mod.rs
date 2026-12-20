//! Versioned interface definitions. `latest()` refers to the pinned reference
//! corpus. Select `version("0.3.0")` for an explicit historical target.
use super::{Function, Interface, Requirement, StandardProvider, UserType};
use crate::{
    spec::{map, option, user_type, vector},
    xdr::{ScSpecTypeBytesN, ScSpecTypeDef, ScSpecTypeDef::*},
};
use std::{collections::BTreeMap, sync::LazyLock};

/// Available interface revisions for one SEP.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Catalog {
    latest: &'static str,
    versions: BTreeMap<&'static str, StandardProvider>,
}
impl Catalog {
    fn build(sep: u64, versions: &'static [&'static str], make: fn(&str) -> Interface) -> Self {
        Self {
            latest: versions[versions.len() - 1],
            versions: versions
                .iter()
                .map(|&v| (v, StandardProvider::new(sep, v, make(v))))
                .collect(),
        }
    }
    /// Most recent revision included in this catalog.
    pub fn latest(&self) -> &StandardProvider {
        &self.versions[self.latest]
    }
    /// Look up an exact version string.
    pub fn version(&self, v: &str) -> std::option::Option<&StandardProvider> {
        self.versions.get(v)
    }
    /// Iterate every available provider in catalog key order.
    pub fn versions(&self) -> impl Iterator<Item = &StandardProvider> {
        self.versions.values()
    }
}

fn udt(name: &'static str) -> ScSpecTypeDef {
    user_type(name).expect("built-in type names fit the XDR bound")
}
/// SEP-40 price feed interface.
pub static SEP40: LazyLock<Catalog> = LazyLock::new(|| {
    Catalog::build(40, &["0.1.0"], |_| {
        Interface::new(
            "price-feed",
            "Price Feed",
            [
                Function::new("base").output(udt("Asset")),
                Function::new("assets").output(vector(udt("Asset"))),
                Function::new("decimals").output(U32),
                Function::new("resolution").output(U32),
                Function::new("price")
                    .input("asset", udt("Asset"))
                    .input("timestamp", U64)
                    .output(option(udt("PriceData"))),
                Function::new("prices")
                    .input("asset", udt("Asset"))
                    .input("records", U32)
                    .output(option(vector(udt("PriceData")))),
                Function::new("lastprice")
                    .input("asset", udt("Asset"))
                    .output(option(udt("PriceData"))),
            ],
        )
        .with_types([
            UserType::union(
                "Asset",
                [
                    ("Stellar", Some(vec![Address])),
                    ("Other", Some(vec![Symbol])),
                ],
            ),
            UserType::structure("PriceData", [("price", I128), ("timestamp", U64)]),
        ])
    })
});

fn token(v: &str) -> Interface {
    let destination = match v {
        "0.1.0" | "0.2.0" | "0.3.0" => Address,
        _ => MuxedAddress,
    };
    let mut definition = Interface::new(
        "token",
        "Token",
        [
            Function::new("allowance")
                .input("from", Address)
                .input("spender", Address)
                .output(I128),
            Function::new("approve")
                .input("from", Address)
                .input("spender", Address)
                .input("amount", I128)
                .input("live_until_ledger", U32),
            Function::new("balance").input("id", Address).output(I128),
            Function::new("transfer")
                .input("from", Address)
                .input("to", destination)
                .input("amount", I128),
            Function::new("transfer_from")
                .input("spender", Address)
                .input("from", Address)
                .input("to", Address)
                .input("amount", I128),
            Function::new("burn")
                .input("from", Address)
                .input("amount", I128),
            Function::new("burn_from")
                .input("spender", Address)
                .input("from", Address)
                .input("amount", I128),
            Function::new("decimals").output(U32),
            Function::new("name").output(String),
            Function::new("symbol").output(String),
        ],
    );
    if v == "0.1.0" {
        definition.functions.push(
            Function::new("spendable_balance")
                .input("id", Address)
                .output(I128),
        )
    }
    definition
}
/// SEP-41 token standard across its supported revisions.
pub static SEP41: LazyLock<Catalog> = LazyLock::new(|| {
    Catalog::build(
        41,
        &[
            "0.1.0", "0.2.0", "0.3.0", "0.4.0", "0.4.1", "0.5.0", "0.5.1", "0.5.2",
        ],
        token,
    )
});

/// SEP-44 token memo extension.
pub static SEP44: LazyLock<Catalog> = LazyLock::new(|| {
    Catalog::build(44, &["0.1.0", "0.2.0", "0.2.1"], |_| {
        Interface::new(
            "token-memo-extension",
            "Token Memo Extension",
            [Function::new("transfer_memo")
                .input("from", Address)
                .input("to", Address)
                .input("amount", I128)
                .input("memo", U64)],
        )
    })
});

fn unsigned(name: &str) -> Requirement {
    Requirement::variable(name, [U32, U64, U128, U256])
}
/// SEP-50 non-fungible token interface.
pub static SEP50: LazyLock<Catalog> = LazyLock::new(|| {
    Catalog::build(50, &["0.1.0"], |_| {
        Interface::new(
            "non-fungible-token",
            "Non-Fungible Token",
            [
                Function::new("balance")
                    .input("owner", Address)
                    .output(unsigned("balance")),
                Function::new("owner_of")
                    .input("token_id", unsigned("token-id"))
                    .output(Address),
                Function::new("transfer")
                    .input("from", Address)
                    .input("to", Address)
                    .input("token_id", unsigned("token-id")),
                Function::new("transfer_from")
                    .input("spender", Address)
                    .input("from", Address)
                    .input("to", Address)
                    .input("token_id", unsigned("token-id")),
                Function::new("approve")
                    .input("approver", Address)
                    .input("approved", Address)
                    .input("token_id", unsigned("token-id"))
                    .input("live_until_ledger", U32),
                Function::new("approve_for_all")
                    .input("owner", Address)
                    .input("operator", Address)
                    .input("live_until_ledger", U32),
                Function::new("get_approved")
                    .input("token_id", unsigned("token-id"))
                    .output(option(Address)),
                Function::new("is_approved_for_all")
                    .input("owner", Address)
                    .input("operator", Address)
                    .output(Bool),
                Function::new("name").output(String),
                Function::new("symbol").output(String),
                Function::new("token_uri")
                    .input("token_id", unsigned("token-id"))
                    .output(String),
            ],
        )
    })
});

/// SEP-56 tokenized vault interface.
pub static SEP56: LazyLock<Catalog> = LazyLock::new(|| {
    Catalog::build(56, &["0.1.0", "0.1.1", "0.1.2"], |_| {
        Interface::new(
            "tokenized-vault",
            "Tokenized Vault",
            [
                Function::new("total_supply").output(I128),
                Function::new("query_asset").output(Address),
                Function::new("total_assets").output(I128),
                Function::new("convert_to_shares")
                    .input("assets", I128)
                    .output(I128),
                Function::new("convert_to_assets")
                    .input("shares", I128)
                    .output(I128),
                Function::new("max_deposit")
                    .input("receiver", Address)
                    .output(I128),
                Function::new("preview_deposit")
                    .input("assets", I128)
                    .output(I128),
                Function::new("deposit")
                    .input("assets", I128)
                    .input("receiver", Address)
                    .input("from", Address)
                    .input("operator", Address)
                    .output(I128),
                Function::new("max_mint")
                    .input("receiver", Address)
                    .output(I128),
                Function::new("preview_mint")
                    .input("shares", I128)
                    .output(I128),
                Function::new("mint")
                    .input("shares", I128)
                    .input("receiver", Address)
                    .input("from", Address)
                    .input("operator", Address)
                    .output(I128),
                Function::new("max_withdraw")
                    .input("owner", Address)
                    .output(I128),
                Function::new("preview_withdraw")
                    .input("assets", I128)
                    .output(I128),
                Function::new("withdraw")
                    .input("assets", I128)
                    .input("receiver", Address)
                    .input("owner", Address)
                    .input("operator", Address)
                    .output(I128),
                Function::new("max_redeem")
                    .input("owner", Address)
                    .output(I128),
                Function::new("preview_redeem")
                    .input("shares", I128)
                    .output(I128),
                Function::new("redeem")
                    .input("shares", I128)
                    .input("receiver", Address)
                    .input("owner", Address)
                    .input("operator", Address)
                    .output(I128),
            ],
        )
    })
});

mod sep57;
pub use sep57::*;
