use std::collections::BTreeMap;
use stellar_colibri::{
    error::codes::*,
    strkey::account_id,
    values::*,
    wire,
    xdr::{
        ContractExecutable, ContractId, Hash, MuxedEd25519Account, PoolId, ScContractInstance,
        ScMap, ScMapEntry, ScNonceKey, ScString, ScSymbol, Uint256,
    },
};

#[test]
fn nested_containers() {
    let value = vec![
        BTreeMap::from([(Symbol::new("key").unwrap(), Some((1_i32, true)))]),
        BTreeMap::new(),
    ];
    let encoded = value.to_scval().unwrap();
    assert_eq!(
        Vec::<BTreeMap<Symbol, Option<(i32, bool)>>>::from_scval(&encoded).unwrap(),
        value
    );
    assert!(Vec::<BTreeMap<Symbol, Option<(u32, bool)>>>::from_scval(&encoded).is_err());
}

#[test]
fn abi_result_has_no_tag_vector() {
    let success: AbiResult<i32> = AbiResult::Ok(12);
    let failure: AbiResult<i32> = AbiResult::Err(ScError::Contract(55));
    let ok = success.to_scval().unwrap();
    let err = failure.to_scval().unwrap();
    assert_eq!(ok, ScVal::I32(12));
    assert_eq!(err, ScVal::Error(ScError::Contract(55)));
    assert_eq!(AbiResult::<i32>::from_scval(&ok).unwrap(), success);
    assert_eq!(AbiResult::<i32>::from_scval(&err).unwrap(), failure);
}

#[test]
fn rejects_ambiguous_result_ok() {
    let bad = AbiResult::<ScError>::Ok(ScError::Contract(1));
    assert!(bad.to_scval().unwrap_err().is(SV_001));
}

#[test]
fn rejects_nonerror_result_err() {
    let bad = AbiResult::<(), i32>::Err(0);
    assert!(bad.to_scval().unwrap_err().is(SV_001));
}

#[test]
fn null_containers_sort_before_present() {
    let left = ScVal::Vec(None);
    let right = vector(vec![]).unwrap();
    let v = map([(right.clone(), ScVal::Void), (left.clone(), ScVal::Void)]).unwrap();
    assert_eq!(parse_entries(&v).unwrap()[0].key, left);
    assert!(left < right);
    assert!(ScVal::Map(None) < map([]).unwrap());
}

#[test]
fn rejects_ledger_only_address() {
    let ledger_address = ScAddress::LiquidityPool(PoolId(Hash([1; 32])));
    assert!(
        require_contract_value(&ScVal::Address(ledger_address.clone()))
            .unwrap_err()
            .is(SV_001)
    );
    assert!(ledger_address.to_scval().is_err());
    assert!(MuxedAddress(ledger_address).to_scval().is_err());
}

#[test]
fn generic_contract_addresses() {
    let a = account_id([1; 32]);
    let c = ContractId(Hash([2; 32]));
    let mux = ScAddress::MuxedAccount(MuxedEd25519Account {
        id: 99,
        ed25519: Uint256([3; 32]),
    });
    let values = vector(vec![
        a.to_scval().unwrap(),
        c.to_scval().unwrap(),
        ScVal::Address(mux),
    ])
    .unwrap();
    require_contract_value(&values).unwrap();
    let parts = vector_ref(&values).unwrap();
    assert_eq!(
        stellar_colibri::AccountId::from_scval(&parts[0]).unwrap(),
        a
    );
    assert_eq!(ContractId::from_scval(&parts[1]).unwrap(), c);
    assert!(ContractId::from_scval(&parts[0]).is_err());
    assert!(stellar_colibri::AccountId::from_scval(&parts[1]).is_err());
}

#[test]
fn numeric_and_lexicographic_key_order() {
    let v = map([(ScVal::I32(1), ScVal::Void), (ScVal::I32(-1), ScVal::Void)]).unwrap();
    assert_eq!(map_ref(&v).unwrap()[0].key, ScVal::I32(-1));
    let words = map([
        (string("b").unwrap(), ScVal::Void),
        (string("aa").unwrap(), ScVal::Void),
    ])
    .unwrap();
    assert_eq!(map_ref(&words).unwrap()[0].key, string("aa").unwrap());
    assert!(map([(ScVal::Void, ScVal::Void), (ScVal::Void, ScVal::U32(8))]).is_err());
}

#[test]
fn rejects_nested_system_values() {
    assert!(require_contract_value(&ScVal::Map(None)).is_err());
    assert!(require_contract_value(&ScVal::Vec(None)).is_err());
    let system = record([("illegal", ScVal::LedgerKeyContractInstance)]).unwrap();
    assert!(require_contract_value(&system).is_err());
    let bad = ScVal::Symbol(ScSymbol("!".try_into().unwrap()));
    assert!(require_contract_value(&map([(bad, ScVal::Void)]).unwrap()).is_err());
}

#[test]
fn validates_nested_canonical_map() {
    let data = record([("symbol", symbol("x").unwrap()), ("value", ScVal::I32(1))]).unwrap();
    require_contract_value(&data).unwrap();
}

#[test]
fn rejects_unordered_generic_records() {
    let first = ScMapEntry {
        key: ScVal::U32(2),
        val: ScVal::Void,
    };
    let last = ScMapEntry {
        key: ScVal::U32(1),
        val: ScVal::Void,
    };
    let v = ScVal::Map(Some(ScMap(vec![first, last].try_into().unwrap())));
    assert!(require_contract_value(&v).is_err());
}

#[test]
fn rejects_excessive_contract_nesting() {
    let mut v = ScVal::Void;
    for _ in 0..101 {
        v = vector(vec![v]).unwrap();
    }
    assert!(require_contract_value(&v).is_err());
}

#[test]
fn xdr_failures_are_value_errors() {
    assert!(i32::from_xdr(&[3, 2]).unwrap_err().is(SV_001));
    assert!(String::from_base64("!").unwrap_err().is(SV_001));
    assert!(i32::from_scval(&ScVal::U32(1)).unwrap_err().is(SV_002));
    assert!(schema_error("unknown").is(SV_003));
}

#[test]
fn exact_variant_arity() {
    let v = union("Pair", vec![ScVal::Bool(true), ScVal::I32(1)]).unwrap();
    let (tag, fields) = split_union(&v).unwrap();
    assert_eq!(tag.as_str(), "Pair");
    assert_eq!(fields.len(), 2);
    assert!(split_union(&vector(vec![]).unwrap()).is_err());
    assert!(split_union(&vector(vec![ScVal::I32(1)]).unwrap()).is_err());
    assert!(split_union(&ScVal::Void).is_err());
    assert!(exact_vector(&v, 2).is_err());
    assert!(union("?", vec![]).is_err());
}

#[test]
fn stable_diagnostics() {
    let failure = u32::from_scval(&ScVal::Bool(true)).unwrap_err();
    assert_eq!(failure.code, "SV_002");
    assert_eq!(failure.source, "@colibri/core/values");
    assert_eq!(failure.data().unwrap()["expected"], "u32");
    assert_eq!(failure.data().unwrap()["actual"], "bool");
}

#[test]
fn typed_and_raw_round_trip() {
    let wrapped = Box::new(vec![Some(1_u64), None, Some(12)]);
    let encoded = wrapped.to_xdr().unwrap();
    let raw = wire::decode::<ScVal>(&encoded).unwrap();
    assert_eq!(Box::<Vec<Option<u64>>>::from_scval(&raw).unwrap(), wrapped);
    assert_eq!(ScVal::from_scval(&raw).unwrap().to_scval().unwrap(), raw);
}

#[test]
fn signed_32_extremes() {
    assert_eq!(i32::from_xdr(&0i32.to_xdr().unwrap()).unwrap(), 0);
    assert_eq!(i32::MIN.to_scval().unwrap(), ScVal::I32(i32::MIN));
    assert_eq!(
        i32::from_xdr(&i32::MAX.to_xdr().unwrap()).unwrap(),
        i32::MAX
    );
}

#[test]
fn unsigned_32_extremes() {
    assert_eq!(u32::from_xdr(&0u32.to_xdr().unwrap()).unwrap(), 0);
    assert_eq!(u32::MIN.to_scval().unwrap(), ScVal::U32(0));
    assert_eq!(
        u32::from_xdr(&u32::MAX.to_xdr().unwrap()).unwrap(),
        u32::MAX
    );
}

#[test]
fn signed_64_extremes() {
    assert_eq!(i64::from_xdr(&0i64.to_xdr().unwrap()).unwrap(), 0);
    assert_eq!(i64::MIN.to_scval().unwrap(), ScVal::I64(i64::MIN));
    assert_eq!(
        i64::from_xdr(&i64::MAX.to_xdr().unwrap()).unwrap(),
        i64::MAX
    );
    assert!(i64::from_scval(&ScVal::U64(0)).is_err());
}

#[test]
fn unsigned_64_extremes() {
    assert_eq!(u64::from_xdr(&0u64.to_xdr().unwrap()).unwrap(), 0);
    assert_eq!(
        u64::from_xdr(&u64::MAX.to_xdr().unwrap()).unwrap(),
        u64::MAX
    );
    assert!(u64::from_scval(&ScVal::U32(0)).is_err());
}

#[test]
fn signed_128_extremes() {
    assert_eq!(i128::from_xdr(&0i128.to_xdr().unwrap()).unwrap(), 0);
    assert_eq!(
        i128::from_xdr(&i128::MIN.to_xdr().unwrap()).unwrap(),
        i128::MIN
    );
    assert_eq!(
        i128::from_xdr(&i128::MAX.to_xdr().unwrap()).unwrap(),
        i128::MAX
    );
    assert!(i128::from_scval(&ScVal::Void).is_err());
}

#[test]
fn unsigned_128_extremes() {
    assert_eq!(u128::from_xdr(&0u128.to_xdr().unwrap()).unwrap(), 0);
    assert_eq!(
        u128::from_xdr(&u128::MAX.to_xdr().unwrap()).unwrap(),
        u128::MAX
    );
    assert!(u128::from_scval(&ScVal::Void).is_err());
}

#[test]
fn signed_256_extremes() {
    assert_eq!(
        I256::from_xdr(&I256::ZERO.to_xdr().unwrap()).unwrap(),
        I256::ZERO
    );
    assert_eq!(
        I256::from_xdr(&I256::MIN.to_xdr().unwrap()).unwrap(),
        I256::MIN
    );
    assert_eq!(
        I256::from_xdr(&I256::MAX.to_xdr().unwrap()).unwrap(),
        I256::MAX
    );
    assert!(I256::from_scval(&ScVal::Void).is_err());
}

#[test]
fn unsigned_256_extremes() {
    assert_eq!(
        U256::from_xdr(&U256::ZERO.to_xdr().unwrap()).unwrap(),
        U256::ZERO
    );
    assert_eq!(
        U256::from_xdr(&U256::MAX.to_xdr().unwrap()).unwrap(),
        U256::MAX
    );
    assert!(U256::from_scval(&ScVal::Void).is_err());
}

#[test]
fn timepoint_and_duration_are_distinct() {
    let time = TimePoint(77);
    let elapsed = Duration(77);
    assert_eq!(
        Duration::from_xdr(&elapsed.to_xdr().unwrap()).unwrap(),
        elapsed
    );
    assert_eq!(TimePoint::from_xdr(&time.to_xdr().unwrap()).unwrap(), time);
    assert!(Duration::from_scval(&time.to_scval().unwrap()).is_err());
    assert!(TimePoint::from_scval(&elapsed.to_scval().unwrap()).is_err());
    assert!(u64::from_scval(&time.to_scval().unwrap()).is_err());
}

#[test]
fn symbols_validate_charset_and_byte_limit() {
    let ok: Symbol = "Hello_123".parse().unwrap();
    assert_eq!(ok.to_string(), "Hello_123");
    assert_eq!(ok.into_inner(), ScSymbol::try_from("Hello_123").unwrap());
    assert!(Symbol::new("x-y").is_err());
    assert!(Symbol::new(&"x".repeat(32)).is_ok());
    assert!(Symbol::new(&"x".repeat(33)).is_err());
}

#[test]
fn strings_preserve_bom_and_validate_utf8() {
    let original = "\u{feff}合同".to_string();
    assert_eq!(
        String::from_base64(&original.to_base64().unwrap()).unwrap(),
        original
    );
    assert!(String::from_scval(&ScVal::String(ScString(vec![0xff].try_into().unwrap()))).is_err());
    assert!(String::from_scval(&ScVal::Void).is_err());
}

#[test]
fn void_and_bool_are_strict() {
    assert_eq!(().to_scval().unwrap(), ScVal::Void);
    <()>::from_scval(&ScVal::Void).unwrap();
    assert!(<()>::from_scval(&ScVal::Bool(false)).is_err());
    assert!(bool::from_scval(&ScVal::U32(1)).is_err());
}

#[test]
fn snapshots_bytes() {
    let mut value = Bytes(vec![1, 2, 3]);
    let raw = value.to_scval().unwrap();
    value.0.fill(0);
    let mut output = Bytes::from_scval(&raw).unwrap();
    output.0[0] = 3;
    assert_eq!(bytes_ref(&raw).unwrap(), &[1, 2, 3]);
    assert_eq!(raw.to_xdr().unwrap(), wire::encode(&raw).unwrap());
}

#[test]
fn fixed_bytes_must_match() {
    let raw = [3u8; 32].to_scval().unwrap();
    assert_eq!(<[u8; 32]>::from_scval(&raw).unwrap(), [3u8; 32]);
    assert!(<[u8; 31]>::from_scval(&raw).is_err());
    assert!(<[u8; 32]>::from_scval(&ScVal::Void).is_err());
}

#[test]
fn muxed_address_is_explicit() {
    let m = ScAddress::MuxedAccount(MuxedEd25519Account {
        id: u64::MAX,
        ed25519: Uint256([7; 32]),
    });
    let v = address(&m.to_string()).unwrap();
    assert!(ScAddress::from_scval(&v).is_err());
    assert!(m.to_scval().is_err());
    let mux = MuxedAddress::from_scval(&v).unwrap();
    assert_eq!(mux.0, m);
    assert_eq!(mux.to_scval().unwrap(), v);
    let g = ScAddress::Account(account_id([0; 32]));
    assert_eq!(ScAddress::from_scval(&g.to_scval().unwrap()).unwrap(), g);
    assert!(address("invalid").is_err());
    assert!(address_value(&ScVal::Void, true).is_err());
}

#[test]
fn error_domains_and_codes() {
    let c = ScErrorCode::MissingValue;
    assert_eq!(error_parts(&ScError::Context(c)), ("sceContext", 3));
    assert_eq!(error_parts(&ScError::Storage(c)), ("sceStorage", 3));
    assert_eq!(error_parts(&ScError::Object(c)), ("sceObject", 3));
    assert_eq!(error_parts(&ScError::Crypto(c)), ("sceCrypto", 3));
    assert_eq!(error_parts(&ScError::Events(c)), ("sceEvents", 3));
    assert_eq!(error_parts(&ScError::Budget(c)), ("sceBudget", 3));
    assert_eq!(error_parts(&ScError::Value(c)), ("sceValue", 3));
    assert_eq!(error_parts(&ScError::Auth(c)), ("sceAuth", 3));
    let err = ScError::WasmVm(c);
    assert_eq!(ScError::from_xdr(&err.to_xdr().unwrap()).unwrap(), err);
    assert!(ScError::from_scval(&ScVal::Void).is_err());
}

#[test]
fn preserves_complete_system_payload() {
    let storage = ScMap(
        vec![ScMapEntry {
            key: symbol("key").unwrap(),
            val: ScVal::U32(1),
        }]
        .try_into()
        .unwrap(),
    );
    let instance = ScContractInstance {
        executable: ContractExecutable::Wasm(Hash([9; 32])),
        storage: Some(storage),
    };
    assert_eq!(
        ScContractInstance::from_xdr(&instance.to_xdr().unwrap()).unwrap(),
        instance
    );
    assert!(ScContractInstance::from_scval(&ScVal::Void).is_err());
    let nonce = ScNonceKey { nonce: -1 };
    assert_eq!(
        ScNonceKey::from_xdr(&nonce.to_xdr().unwrap()).unwrap(),
        nonce
    );
    assert!(ScNonceKey::from_scval(&ScVal::Void).is_err());
    let tag = ScVal::ExecutableTag(ScString(vec![0xfe].try_into().unwrap()));
    assert_eq!(ScVal::from_xdr(&tag.to_xdr().unwrap()).unwrap(), tag);
}

#[test]
fn record_fields_are_named() {
    let v = record([("b", ScVal::Bool(true)), ("a", ScVal::Bool(false))]).unwrap();
    assert_eq!(
        record_field(map_ref(&v).unwrap(), "b").unwrap(),
        &ScVal::Bool(true)
    );
    assert!(record_field(map_ref(&v).unwrap(), "missing").is_err());
    assert!(record([("bad!", ScVal::Void)]).is_err());
    assert!(map_ref(&ScVal::Void).is_err());
}

#[test]
fn value_errors_survive_fallible_conversion() {
    let raw = ScAddress::LiquidityPool(PoolId(Hash([9; 32])));
    assert_eq!(raw.to_xdr().unwrap_err().code, "SV_001");
    assert!(raw.to_base64().is_err());
    assert!(<Vec<u32>>::from_scval(&ScVal::Map(None)).is_err());
    assert!(<BTreeMap<u32, u32>>::from_scval(&ScVal::Void).is_err());
    assert!(exact_vector(&ScVal::Void, 0).is_err());
}
#[test]
fn invalid_address_encoding() {
    assert!(address("not-strkey").unwrap_err().is(SV_001));
}

#[test]
fn failing_result_payloads_preserve_typed_errors() {
    let bad = ScAddress::LiquidityPool(PoolId(Hash([4; 32])));
    let good = ScAddress::Account(account_id([1; 32]));
    type R = AbiResult<ScAddress, ScAddress>;
    assert!(R::Ok(bad.clone()).to_scval().unwrap_err().is(SV_001));
    assert!(R::Err(bad).to_scval().unwrap_err().is(SV_001));
    assert!(R::Err(good.clone()).to_scval().unwrap_err().is(SV_001));
    assert_eq!(
        R::Ok(good.clone()).to_scval().unwrap(),
        ScVal::Address(good)
    );
}

#[test]
fn typed_map_rejects_non_address_keys_and_values() {
    type Accounts = BTreeMap<ScAddress, ScAddress>;
    let good = ScAddress::Account(account_id([0; 32]));
    let bad = ScAddress::LiquidityPool(PoolId(Hash([3; 32])));
    let valid = Accounts::from([(good.clone(), good.clone())]);
    assert_eq!(
        Accounts::from_scval(&valid.to_scval().unwrap()).unwrap(),
        valid
    );
    assert!(
        Accounts::from([(bad.clone(), good.clone())])
            .to_scval()
            .is_err()
    );
    assert!(Accounts::from([(good.clone(), bad)]).to_scval().is_err());
    let key = map([(ScVal::Void, good.to_scval().unwrap())]).unwrap();
    assert!(Accounts::from_scval(&key).is_err());
    let value = map([(good.to_scval().unwrap(), ScVal::Void)]).unwrap();
    assert!(Accounts::from_scval(&value).is_err());
    assert!(Accounts::from_scval(&ScVal::Void).is_err());
}

#[test]
fn tuples_preserve_field_positions_and_reject_bad_fields() {
    type Pair = (ScAddress, ScAddress);
    let good = ScAddress::Account(account_id([0; 32]));
    let bad = ScAddress::LiquidityPool(PoolId(Hash([3; 32])));
    let valid = (good.clone(), good.clone());
    assert_eq!(Pair::from_scval(&valid.to_scval().unwrap()).unwrap(), valid);
    assert!((bad.clone(), good.clone()).to_scval().is_err());
    assert!((good.clone(), bad).to_scval().is_err());
    assert!(
        Pair::from_scval(&vector(vec![ScVal::Void, good.to_scval().unwrap()]).unwrap()).is_err()
    );
    assert!(
        Pair::from_scval(&vector(vec![good.to_scval().unwrap(), ScVal::Void]).unwrap()).is_err()
    );
    assert!(Pair::from_scval(&ScVal::Void).is_err());
}
#[test]
fn result_error_enums_encode_as_contract_errors() {
    type R = AbiResult<bool, u32>;
    let v = R::Err(99).to_scval().unwrap();
    assert_eq!(v, ScVal::Error(ScError::Contract(99)));
    assert_eq!(R::from_scval(&v).unwrap(), R::Err(99));
    assert_eq!(R::from_scval(&ScVal::Bool(true)).unwrap(), R::Ok(true));
    let host = ScVal::Error(ScError::Storage(ScErrorCode::InternalError));
    assert!(R::from_scval(&host).is_err());
}

#[test]
fn typed_vectors_require_real_payloads() {
    assert_eq!(
        Vec::<u32>::from_scval(&vector(vec![ScVal::U32(5)]).unwrap()).unwrap(),
        vec![5]
    );
    assert!(Vec::<u32>::from_scval(&ScVal::Vec(None)).is_err());
}
