//! Check the digest of each ordered column of deterministic regression cases.
//! Only digests live in the tree. Inputs are SHA-256(label || decimal index),
//! with big-endian integer fields and no host-dependent random state.
use serde_json::Value;
use stellar_colibri::{
    Amount, Sep35OperationId, SorobanValue, Toid,
    amount::{
        BigInt, ExcessFraction, FormatOptions, from_decimals, from_decimals_with, to_decimals,
        to_decimals_with,
    },
    asset::issued_asset,
    hash,
    helpers::{asset_contract_id, calculate_contract_id},
    network::{MAINNET, TESTNET},
    strkey::account_id,
    values::{I256, U256},
    xdr::{ContractId, Hash, ScAddress},
};

const COUNT: usize = 1024;
fn sample(index: usize) -> [u8; 32] {
    hash(format!("colibri-rust/{index}"))
}
fn column(key: &str) -> String {
    let fixture: Value = serde_json::from_str(include_str!("properties.json")).unwrap();
    assert_eq!(fixture["samples"], COUNT);
    fixture["columns"][key].as_str().unwrap().to_owned()
}
fn digest(rows: impl Iterator<Item = String>) -> String {
    hex::encode(hash(rows.collect::<Vec<_>>().join("\n")))
}

#[test]
fn u32_wire_bytes_and_decode_agree_across_the_full_width() {
    let actual = digest((0..COUNT).map(|i| {
        let number = u32::from_be_bytes(sample(i)[..4].try_into().unwrap());
        let wire = number.to_base64().unwrap();
        let decoded = u32::from_base64(&wire).unwrap();
        format!("{wire}|{decoded}")
    }));
    assert_eq!(actual, column("u32"));
}

#[test]
fn i32_wire_bytes_and_decode_agree_across_both_signs() {
    let actual = digest((0..COUNT).map(|i| {
        let number = i32::from_be_bytes(sample(i)[..4].try_into().unwrap());
        let wire = number.to_base64().unwrap();
        let decoded = i32::from_base64(&wire).unwrap();
        format!("{wire}|{decoded}")
    }));
    assert_eq!(actual, column("i32"));
}

#[test]
fn u64_wire_bytes_and_decode_preserve_large_unsigned_integers() {
    let actual = digest((0..COUNT).map(|i| {
        let number = u64::from_be_bytes(sample(i)[..8].try_into().unwrap());
        let wire = number.to_base64().unwrap();
        let decoded = u64::from_base64(&wire).unwrap();
        format!("{wire}|{decoded}")
    }));
    assert_eq!(actual, column("u64"));
}

#[test]
fn i64_wire_bytes_and_decode_preserve_large_signed_integers() {
    let actual = digest((0..COUNT).map(|i| {
        let number = i64::from_be_bytes(sample(i)[..8].try_into().unwrap());
        let wire = number.to_base64().unwrap();
        let decoded = i64::from_base64(&wire).unwrap();
        format!("{wire}|{decoded}")
    }));
    assert_eq!(actual, column("i64"));
}

#[test]
fn u128_wire_bytes_and_decode_preserve_both_limbs() {
    let actual = digest((0..COUNT).map(|i| {
        let number = u128::from_be_bytes(sample(i)[..16].try_into().unwrap());
        let wire = number.to_base64().unwrap();
        let decoded = u128::from_base64(&wire).unwrap();
        format!("{wire}|{decoded}")
    }));
    assert_eq!(actual, column("u128"));
}

#[test]
fn i128_wire_bytes_and_decode_preserve_the_signed_high_limb() {
    let actual = digest((0..COUNT).map(|i| {
        let number = i128::from_be_bytes(sample(i)[..16].try_into().unwrap());
        let wire = number.to_base64().unwrap();
        let decoded = i128::from_base64(&wire).unwrap();
        format!("{wire}|{decoded}")
    }));
    assert_eq!(actual, column("i128"));
}

#[test]
fn u256_wire_bytes_and_decode_preserve_all_four_limbs() {
    let actual = digest((0..COUNT).map(|i| {
        let number = U256::from_be_bytes(sample(i));
        let wire = number.to_base64().unwrap();
        let decoded = U256::from_base64(&wire).unwrap();
        format!("{wire}|{decoded}")
    }));
    assert_eq!(actual, column("u256"));
}

#[test]
fn i256_wire_bytes_and_decode_preserve_twos_complement() {
    let actual = digest((0..COUNT).map(|i| {
        let number = I256::from_be_bytes(sample(i));
        let wire = number.to_base64().unwrap();
        let decoded = I256::from_base64(&wire).unwrap();
        format!("{wire}|{decoded}")
    }));
    assert_eq!(actual, column("i256"));
}

#[test]
fn classic_amounts_preserve_every_stroop() {
    let actual = digest((0..COUNT).map(|i| {
        let units = i64::from_be_bytes(sample(i)[24..].try_into().unwrap()) & i64::MAX;
        let printed = Amount::from_stroops(units).unwrap().to_string();
        let parsed = printed.parse::<Amount>().unwrap().stroops();
        format!("{printed}|{parsed}")
    }));
    assert_eq!(actual, column("classic"));
}

#[test]
fn scales_zero_through_eighty_preserve_the_256_bit_signed_magnitude() {
    let actual = digest((0..COUNT).map(|i| {
        let raw = sample(i);
        let scale = i32::from(raw[12] % 81);
        let text = to_decimals(BigInt::from_signed_bytes_be(&raw), scale).unwrap();
        let parsed = from_decimals(text.as_str(), scale).unwrap();
        format!("{text}|{parsed}")
    }));
    assert_eq!(actual, column("decimals"));
}

#[test]
fn precision_caps_and_trailing_zeros_have_the_same_textual_representation() {
    let actual = digest((0..COUNT).map(|i| {
        let raw = sample(i);
        let scale = i32::from(raw[12] % 81);
        to_decimals_with(
            BigInt::from_signed_bytes_be(&raw),
            scale,
            FormatOptions {
                max_fraction_digits: Some(i32::from(raw[14] % 39)),
                trim_trailing_zeros: raw[15] & 1 == 0,
            },
        )
        .unwrap()
    }));
    assert_eq!(actual, column("shortened"));
}

#[test]
fn shifting_scientific_coefficients_truncates_towards_zero() {
    let actual = digest((0..COUNT).map(|i| {
        let raw = sample(i);
        let signed = i64::from_be_bytes(raw[8..16].try_into().unwrap());
        let exponent = i32::from(raw[0] % 49) - 24;
        let text = format!("{signed}.{}e{exponent}", raw[1]);
        from_decimals_with(text, i32::from(raw[12] % 81), ExcessFraction::Truncate)
            .unwrap()
            .to_string()
    }));
    assert_eq!(actual, column("scientific"));
}

#[test]
fn historical_operation_ids_keep_the_rpc_offset_and_recover_the_source_position() {
    let actual = digest((0..COUNT).map(|i| {
        let raw = sample(i);
        let ledger = u32::from_be_bytes(raw[..4].try_into().unwrap()) & 0x7fff_ffff;
        let tx = u32::from_be_bytes(raw[4..8].try_into().unwrap()) % 1_048_575 + 1;
        let op = u32::from(u16::from_be_bytes(raw[8..10].try_into().unwrap())) % 4095 + 1;
        let id = Toid::new(ledger, tx, op).unwrap().to_string();
        let p = id.parse::<Toid>().unwrap().position();
        format!(
            "{id}|{}/{}/{}",
            p.ledger_sequence, p.transaction_order, p.operation_index
        )
    }));
    assert_eq!(actual, column("toid"));
}

#[test]
fn sep35_ids_keep_the_one_based_index_and_recover_the_source_position() {
    let actual = digest((0..COUNT).map(|i| {
        let raw = sample(i);
        let ledger = u32::from_be_bytes(raw[..4].try_into().unwrap()) & 0x7fff_ffff;
        let tx = u32::from_be_bytes(raw[4..8].try_into().unwrap()) % 1_048_575 + 1;
        let op = u32::from(u16::from_be_bytes(raw[8..10].try_into().unwrap())) % 4095 + 1;
        let id = Sep35OperationId::new(ledger, tx, op).unwrap().to_string();
        let p = id.parse::<Sep35OperationId>().unwrap().position();
        format!(
            "{id}|{}/{}/{}",
            p.ledger_sequence, p.transaction_order, p.operation_index
        )
    }));
    assert_eq!(actual, column("sep35"));
}

#[test]
fn stellar_asset_contract_ids_agree_for_codes_of_all_lengths() {
    let actual = digest((0..COUNT).map(|i| {
        let raw = sample(i);
        let network = if i % 2 == 0 { TESTNET } else { MAINNET };
        let code = hex::encode(hash(format!("salt/{i}")));
        let asset = issued_asset(&code[..1 + usize::from(raw[3] % 12)], account_id(raw)).unwrap();
        asset_contract_id(network, &asset).unwrap().to_string()
    }));
    assert_eq!(actual, column("asset"));
}

#[test]
fn account_and_contract_deployers_derive_the_same_network_bound_contract_ids() {
    let actual = digest((0..COUNT).map(|i| {
        let raw = sample(i);
        let network = if i % 2 == 0 { TESTNET } else { MAINNET };
        let source = if raw[7] & 1 == 1 {
            ScAddress::Account(account_id(raw))
        } else {
            ScAddress::Contract(ContractId(Hash(raw)))
        };
        calculate_contract_id(network, &source, hash(format!("salt/{i}")))
            .unwrap()
            .to_string()
    }));
    assert_eq!(actual, column("contract"));
}
