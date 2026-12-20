use Parsed::{Bool as Truth, Bytes as Binary, Integer, List, Map, Null, Record, Text};
use num_bigint::BigInt;
use std::collections::BTreeMap;
use stellar_colibri::{
    strkey::account_id,
    values::*,
    wire,
    xdr::{
        ContractExecutable, ContractExecutableExternalRef, ContractId, Hash, ScContractInstance,
        ScMap, ScMapEntry, ScNonceKey, ScString, ScSymbol,
    },
};

fn entry(key: ScVal, val: ScVal) -> ScMapEntry {
    ScMapEntry { key, val }
}
fn raw_map(items: Vec<ScMapEntry>) -> ScVal {
    ScVal::Map(Some(ScMap(items.try_into().unwrap())))
}
fn instance(executable: ContractExecutable) -> ScVal {
    ScVal::ContractInstance(ScContractInstance {
        executable,
        storage: None,
    })
}

#[test]
fn distinguishes_symbol_from_string_key() {
    let value = map([
        (string("id").unwrap(), ScVal::U32(1)),
        (symbol("id").unwrap(), ScVal::U32(2)),
    ])
    .unwrap();
    let entries = parse_entries(&value).unwrap();
    assert_eq!(entries.len(), 2);
    assert_ne!(entries[0].key, entries[1].key);
    assert_eq!(parse_scval(&value).get("id"), Some(&Integer(2.into())));
}

#[test]
fn borrows_nested_entries_without_changing_bytes() {
    let nested = record([("name", string("original").unwrap())]).unwrap();
    let wire = map([(ScVal::U32(1), nested.clone())]).unwrap();
    let before = wire::encode(&wire).unwrap();
    let entries = parse_entries(&wire).unwrap();
    assert_eq!(entries[0].val, nested);
    assert_eq!(wire::encode(&wire).unwrap(), before);
}

#[test]
fn raw_entries_preserve_duplicates_and_order() {
    let value = raw_map(vec![
        entry(ScVal::U32(3), ScVal::Void),
        entry(ScVal::U32(1), ScVal::Void),
        entry(ScVal::U32(1), ScVal::Bool(true)),
    ]);
    let pairs = parse_entries(&value).unwrap();
    assert_eq!(pairs[0].key, ScVal::U32(3));
    assert_eq!(pairs.len(), 3);
    assert_eq!(pairs[1].key, pairs[2].key);
    assert!(map_ref(&value).is_err());
}

#[test]
fn empty_or_null_map_yields_no_entries() {
    assert!(parse_entries(&raw_map(vec![])).unwrap().is_empty());
    assert!(parse_entries(&ScVal::Map(None)).unwrap().is_empty());
}

#[test]
fn map_entry_mismatch() {
    assert_eq!(parse_entries(&ScVal::Void).unwrap_err().code, "HLP_XDR_09");
}

#[test]
fn void_is_null() {
    assert_eq!(parse_scval(&ScVal::Void), Null);
}

#[test]
fn true_value() {
    assert_eq!(parse_scval(&ScVal::Bool(true)), Truth(true));
}

#[test]
fn false_value() {
    assert_eq!(parse_scval(&ScVal::Bool(false)), Truth(false));
}

#[test]
fn unsigned_32() {
    assert_eq!(parse_scval(&ScVal::U32(42)), Integer(42.into()));
}

#[test]
fn unsigned_32_max() {
    assert_eq!(parse_scval(&ScVal::U32(u32::MAX)), Integer(u32::MAX.into()));
}

#[test]
fn positive_signed_32() {
    assert_eq!(parse_scval(&ScVal::I32(4)), Integer(4.into()));
}

#[test]
fn negative_signed_32() {
    assert_eq!(parse_scval(&ScVal::I32(-1)), Integer((-1).into()));
}

#[test]
fn signed_zero() {
    assert_eq!(parse_scval(&ScVal::I32(0)), Integer(0.into()));
}

#[test]
fn unsigned_64_max() {
    assert_eq!(parse_scval(&ScVal::U64(u64::MAX)), Integer(u64::MAX.into()));
}

#[test]
fn positive_signed_64() {
    assert_eq!(parse_scval(&ScVal::I64(7)), Integer(7.into()));
}

#[test]
fn negative_signed_64() {
    assert_eq!(parse_scval(&ScVal::I64(-42)), Integer((-42).into()));
}

#[test]
fn unsigned_128() {
    assert_eq!(
        parse_scval(&ScVal::from(u128::MAX)),
        Integer(u128::MAX.into())
    );
}

#[test]
fn signed_128() {
    assert_eq!(
        parse_scval(&ScVal::from(i128::MIN)),
        Integer(i128::MIN.into())
    );
}

#[test]
fn unsigned_256() {
    let value = ScVal::U256(U256::MAX.to_string().parse().unwrap());
    assert_eq!(parse_scval(&value), Integer((BigInt::from(1) << 256) - 1));
}

#[test]
fn negative_signed_256() {
    let value = ScVal::I256((-I256::new(3)).to_string().parse().unwrap());
    assert_eq!(parse_scval(&value), Integer((-3).into()));
}

#[test]
fn timepoint_value() {
    assert_eq!(
        parse_scval(&ScVal::Timepoint(TimePoint(19))),
        Integer(19.into())
    );
}

#[test]
fn duration_value() {
    assert_eq!(
        parse_scval(&ScVal::Duration(Duration(23))),
        Integer(23.into())
    );
}

#[test]
fn symbol_text() {
    assert_eq!(parse_scval(&symbol("topic").unwrap()), Text("topic".into()));
}

#[test]
fn symbol_underscore() {
    assert_eq!(
        parse_scval(&symbol("hello_world").unwrap()),
        Text("hello_world".into())
    );
}

#[test]
fn string_text() {
    assert_eq!(
        parse_scval(&string("こんにちは🪿").unwrap()),
        Text("こんにちは🪿".into())
    );
}

#[test]
fn empty_string() {
    assert_eq!(parse_scval(&string("").unwrap()), Text(String::new()));
}

#[test]
fn malformed_text_is_lossless() {
    let broken = ScString(vec![0xff].try_into().unwrap());
    assert_eq!(
        parse_scval(&ScVal::String(broken.clone())),
        Binary(vec![0xff])
    );
    assert_eq!(
        parse_scval(&ScVal::ExecutableTag(broken)),
        Binary(vec![0xff])
    );
    assert_eq!(
        parse_scval(&ScVal::Symbol(ScSymbol(vec![0x82].try_into().unwrap()))),
        Binary(vec![0x82])
    );
}

#[test]
fn binary_bytes() {
    assert_eq!(
        parse_scval(&bytes([255, 0, 43]).unwrap()),
        Binary(vec![255, 0, 43])
    );
}

#[test]
fn empty_bytes() {
    assert_eq!(parse_scval(&bytes([]).unwrap()), Binary(vec![]));
}

#[test]
fn hash_length_bytes() {
    assert_eq!(parse_scval(&bytes([1; 32]).unwrap()), Binary(vec![1; 32]));
}

#[test]
fn account_strkey() {
    let account = account_id([0; 32]);
    assert_eq!(
        parse_scval(&account.to_scval().unwrap()),
        Text(account.to_string())
    );
}

#[test]
fn contract_strkey() {
    let contract = ContractId(Hash([1; 32]));
    assert_eq!(
        parse_scval(&contract.to_scval().unwrap()),
        Text(contract.to_string())
    );
}

#[test]
fn vector_of_values() {
    assert_eq!(
        parse_scval(&vector(vec![ScVal::U32(5)]).unwrap()),
        List(vec![Integer(5.into())])
    );
}

#[test]
fn empty_vector() {
    assert_eq!(parse_scval(&vector(vec![]).unwrap()), List(vec![]));
}

#[test]
fn mixed_vector() {
    assert_eq!(
        parse_scval(&vector(vec![ScVal::Bool(true), ScVal::Void]).unwrap()),
        List(vec![Truth(true), Null])
    );
}

#[test]
fn nested_vector() {
    assert_eq!(
        parse_scval(&vector(vec![vector(vec![]).unwrap()]).unwrap()),
        List(vec![List(vec![])])
    );
}

#[test]
fn null_vector_projects_empty() {
    assert_eq!(parse_scval(&ScVal::Vec(None)), List(vec![]));
}

#[test]
fn symbol_keyed_record() {
    assert_eq!(
        parse_scval(&record([("n", ScVal::Void)]).unwrap()).get("n"),
        Some(&Null)
    );
}

#[test]
fn string_keyed_record() {
    let v = map([(string("key").unwrap(), ScVal::Bool(false))]).unwrap();
    assert_eq!(parse_scval(&v).get("key"), Some(&Truth(false)));
}

#[test]
fn empty_map_is_record() {
    assert_eq!(parse_scval(&map([]).unwrap()), Record(BTreeMap::new()));
}

#[test]
fn null_map_is_record() {
    assert_eq!(parse_scval(&ScVal::Map(None)), Record(BTreeMap::new()));
}

#[test]
fn invalid_utf8_key_is_binary() {
    let value = map([(
        ScVal::String(ScString(vec![0x80].try_into().unwrap())),
        ScVal::Void,
    )])
    .unwrap();
    assert_eq!(parse_scval(&value), Map(vec![(Binary(vec![128]), Null)]));
}

#[test]
fn integer_keyed_map() {
    assert_eq!(
        parse_scval(&map([(ScVal::I32(-1), ScVal::Void)]).unwrap()),
        Map(vec![(Integer((-1).into()), Null)])
    );
}

#[test]
fn mixed_keys_preserve_map_form() {
    let mixed = map([
        (ScVal::I32(4), ScVal::Void),
        (symbol("key").unwrap(), ScVal::Void),
    ])
    .unwrap();
    assert_eq!(
        parse_scval(&mixed),
        Map(vec![(Integer(4.into()), Null), (Text("key".into()), Null)])
    );
}

#[test]
fn contract_error_record() {
    let e = parse_scval(&ScVal::Error(ScError::Contract(1234)));
    assert_eq!(e.get("code"), Some(&Integer(1234.into())));
    assert_eq!(e.get("type"), Some(&Text("sceContract".into())));
}

#[test]
fn host_error_record() {
    let e = parse_scval(&ScVal::Error(ScError::WasmVm(ScErrorCode::InvalidInput)));
    assert_eq!(e.get("code"), Some(&Integer(2.into())));
    assert_eq!(e.get("type"), Some(&Text("sceWasmVm".into())));
}

#[test]
fn stellar_asset_instance() {
    assert_eq!(
        parse_scval(&instance(ContractExecutable::StellarAsset)).get("executable"),
        Some(&Text("contractExecutableStellarAsset".into()))
    );
}

#[test]
fn wasm_instance() {
    assert_eq!(
        executable_name(&ContractExecutable::Wasm(Hash([0; 32]))),
        "contractExecutableWasm"
    );
}

#[test]
fn external_executable() {
    let ext = ContractExecutableExternalRef {
        executable_owner: ScAddress::Account(account_id([1; 32])),
        tag: ScString::default(),
    };
    assert_eq!(
        executable_name(&ContractExecutable::ExternalRef(ext)),
        "contractExecutableExternalRef"
    );
}

#[test]
fn contract_instance_key() {
    assert_eq!(
        parse_scval(&ScVal::LedgerKeyContractInstance).get("ledgerKeyType"),
        Some(&Text("contractInstance".into()))
    );
}

#[test]
fn nonce_key() {
    let nonce = ScVal::LedgerKeyNonce(ScNonceKey { nonce: 12345 });
    assert_eq!(
        parse_scval(&nonce).get("ledgerKeyType"),
        Some(&Text("nonce".into()))
    );
}

#[test]
fn unsupported_discriminant() {
    assert_eq!(
        parse_xdr(&999_i32.to_be_bytes()).unwrap_err().code,
        "HLP_XDR_10"
    );
}

#[test]
fn truncated_discriminant() {
    assert_eq!(parse_xdr(&[0, 1]).unwrap_err().code, "HLP_XDR_09");
}

#[test]
fn valid_xdr_scalar() {
    assert_eq!(parse_xdr(&[0, 0, 0, 1]).unwrap(), Null);
}

#[test]
fn multiple_values() {
    assert_eq!(
        parse_scvals(&[ScVal::Void, ScVal::Bool(false)]),
        vec![Null, Truth(false)]
    );
}

#[test]
fn empty_list() {
    assert!(parse_scvals(&[]).is_empty());
}

#[test]
fn single_list() {
    assert_eq!(parse_scvals(&[ScVal::Void]), vec![Null]);
}

#[test]
fn void_name() {
    assert_eq!(type_name(&ScVal::Void), "void");
}

#[test]
fn bool_name() {
    assert_eq!(type_name(&ScVal::Bool(true)), "bool");
}

#[test]
fn u32_name() {
    assert_eq!(type_name(&ScVal::U32(0)), "u32");
}

#[test]
fn i32_name() {
    assert_eq!(type_name(&ScVal::I32(0)), "i32");
}

#[test]
fn u64_name() {
    assert_eq!(type_name(&ScVal::U64(0)), "u64");
}

#[test]
fn i64_name() {
    assert_eq!(type_name(&ScVal::I64(0)), "i64");
}

#[test]
fn u128_name() {
    assert_eq!(type_name(&ScVal::from(0u128)), "u128");
}

#[test]
fn i128_name() {
    assert_eq!(type_name(&ScVal::from(0i128)), "i128");
}

#[test]
fn u256_name() {
    assert_eq!(type_name(&U256::ZERO.to_scval().unwrap()), "u256");
}

#[test]
fn i256_name() {
    assert_eq!(type_name(&I256::ZERO.to_scval().unwrap()), "i256");
}

#[test]
fn timepoint_name() {
    assert_eq!(type_name(&TimePoint(0).to_scval().unwrap()), "timepoint");
}

#[test]
fn duration_name() {
    assert_eq!(type_name(&Duration(0).to_scval().unwrap()), "duration");
}

#[test]
fn symbol_name() {
    assert_eq!(type_name(&symbol("").unwrap()), "symbol");
}

#[test]
fn string_name() {
    assert_eq!(type_name(&string("").unwrap()), "string");
}

#[test]
fn executable_name_is_stable() {
    assert_eq!(
        type_name(&ScVal::ExecutableTag(ScString::default())),
        "executableTag"
    );
}

#[test]
fn bytes_name() {
    assert_eq!(type_name(&bytes([]).unwrap()), "bytes");
}

#[test]
fn address_name() {
    assert_eq!(
        type_name(&account_id([0; 32]).to_scval().unwrap()),
        "address"
    );
}

#[test]
fn vec_name() {
    assert_eq!(type_name(&ScVal::Vec(None)), "vec");
}

#[test]
fn map_name() {
    assert_eq!(type_name(&ScVal::Map(None)), "map");
}

#[test]
fn error_name() {
    assert_eq!(type_name(&ScVal::Error(ScError::Contract(1))), "error");
}

#[test]
fn instance_name() {
    assert_eq!(
        type_name(&instance(ContractExecutable::StellarAsset)),
        "contractInstance"
    );
}

#[test]
fn instance_key_name() {
    assert_eq!(
        type_name(&ScVal::LedgerKeyContractInstance),
        "ledgerKeyContractInstance"
    );
}

#[test]
fn nonce_name() {
    assert_eq!(
        type_name(&ScVal::LedgerKeyNonce(ScNonceKey { nonce: 0 })),
        "ledgerKeyNonce"
    );
}

#[test]
fn unrecognized_kind_id() {
    assert_eq!(type_name_from_id(-1).unwrap_err().code, "HLP_XDR_11");
}

#[test]
fn valid_kind_id() {
    assert_eq!(type_name_from_id(22).unwrap(), "executableTag");
}

#[test]
fn plain_record() {
    assert!(Record(BTreeMap::from([("item".into(), Null)])).is_record());
}

#[test]
fn empty_record() {
    assert!(Record(BTreeMap::new()).is_record());
}

#[test]
fn null_record_guard() {
    assert!(!Null.is_record());
}

#[test]
fn array_record_guard() {
    assert!(!List(vec![]).is_record());
}

#[test]
fn bytes_record_guard() {
    assert!(!Binary(vec![1]).is_record());
}

#[test]
fn map_record_guard() {
    assert!(!Map(vec![]).is_record());
}

#[test]
fn primitive_record_guard() {
    assert!(!Truth(true).is_record());
}

#[test]
fn map_guard() {
    assert!(Map(vec![]).is_map());
}

#[test]
fn populated_map_guard() {
    assert!(Map(vec![(Null, Truth(false))]).is_map());
}

#[test]
fn nonmap_record() {
    assert!(!Record(BTreeMap::new()).is_map());
}

#[test]
fn nonmap_list() {
    assert!(!List(vec![]).is_map());
}

#[test]
fn nonmap_null() {
    assert!(!Null.is_map());
}

#[test]
fn nonmap_primitive() {
    assert!(!Integer(1.into()).is_map());
}

#[test]
fn union_pattern() {
    let v = List(vec![Text("Add".into()), Null]);
    assert_eq!(v.as_union(), Some(("Add", &[Null][..])));
}

#[test]
fn empty_is_not_union() {
    assert_eq!(List(vec![]).as_union(), None);
}

#[test]
fn needs_text_tag() {
    assert_eq!(List(vec![Truth(true)]).as_union(), None);
}

#[test]
fn non_array_union_guard() {
    assert_eq!(Null.as_union(), None);
}

#[test]
fn unit_union() {
    assert_eq!(
        List(vec![Text("Done".into())]).as_union(),
        Some(("Done", &[][..]))
    );
}

#[test]
fn nested_union_field() {
    let v = parse_scval(&union("Put", vec![record([("key", ScVal::U32(4))]).unwrap()]).unwrap());
    assert_eq!(
        v.as_union().unwrap().1[0].get("key"),
        Some(&Integer(4.into()))
    );
}

#[test]
fn transfer_topics() {
    let from = account_id([1; 32]);
    let to = account_id([2; 32]);
    let topics = parse_scvals(&[
        symbol("transfer").unwrap(),
        from.to_scval().unwrap(),
        to.to_scval().unwrap(),
    ]);
    assert_eq!(
        topics,
        vec![
            Text("transfer".into()),
            Text(from.to_string()),
            Text(to.to_string())
        ]
    );
}

#[test]
fn event_data() {
    let data = record([
        ("amount", ScVal::from(123_i128)),
        ("memo", string("gift").unwrap()),
    ])
    .unwrap();
    assert_eq!(parse_scval(&data).get("amount"), Some(&Integer(123.into())));
}

#[test]
fn nested_values() {
    let data = record([(
        "entries",
        vector(vec![map([(ScVal::U32(1), ScVal::Void)]).unwrap()]).unwrap(),
    )])
    .unwrap();
    assert_eq!(
        parse_scval(&data).get("entries"),
        Some(&List(vec![Map(vec![(Integer(1.into()), Null)])]))
    );
    assert!(Null.get("key").is_none());
    assert_eq!(integer(&ScVal::Void), None);
}
