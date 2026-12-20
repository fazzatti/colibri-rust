use serde_json::{Value, json};
use std::str::FromStr;
use stellar_colibri::{
    spec::*,
    strkey::{account_id, muxed_account},
    values::{self as v, ScError as E, ScErrorCode as C, ScVal as V, SorobanValue},
    xdr::{Hash, PoolId, ScAddress, ScSpecTypeBytesN, ScSpecTypeDef as T},
};

fn codec(ty: T) -> Codec {
    Spec::default().codec(&ty).unwrap()
}

#[test]
fn handles_every_primitive_spec_discriminant() {
    let a = account_id([4; 32]);
    let m = muxed_account(&a, u64::MAX);
    let ty = tuple(vec![
        T::Bool,
        T::String,
        T::Symbol,
        T::Duration,
        T::Timepoint,
        T::Address,
        T::MuxedAddress,
        T::Bytes,
        T::BytesN(ScSpecTypeBytesN { n: 2 }),
        T::Void,
        T::Error,
        T::Val,
    ])
    .unwrap();
    let c = codec(ty);
    let input = json!([false,"hello","x",5,6,a.to_string(),m.to_string(),[1],[0,255],null,{"type":"sceContract","code":8},{"nested":[2,"foo"]}]);
    let raw = c.encode(&input).unwrap();
    assert_eq!(c.decode(&raw).unwrap(), input);
}

#[test]
fn supports_all_signed_widths() {
    let c = codec(tuple(vec![T::I32, T::I64, T::I128, T::I256]).unwrap());
    let input: Value = serde_json::from_str(&format!(
        "[{},{},{},{}]",
        i32::MIN,
        i64::MIN,
        i128::MIN,
        v::I256::MIN
    ))
    .unwrap();
    let raw = c.encode(&input).unwrap();
    assert_eq!(c.decode(&raw).unwrap(), input);
}

#[test]
fn supports_all_unsigned_widths() {
    let c = codec(tuple(vec![T::U32, T::U64, T::U128, T::U256]).unwrap());
    let data: Value = serde_json::from_str(&format!(
        "[{},{},{},{}]",
        u32::MAX,
        u64::MAX,
        u128::MAX,
        v::U256::MAX
    ))
    .unwrap();
    let raw = c.encode(&data).unwrap();
    assert_eq!(c.decode(&raw).unwrap(), data);
}

#[test]
fn rejects_fractional_and_overflowing_integers() {
    assert!(codec(T::U32).encode(&json!(1.5)).is_err());
    assert!(codec(T::I32).encode(&json!(2147483648u32)).is_err());
    assert!(codec(T::I64).encode(&json!(true)).is_err());
    assert!(codec(T::U128).encode(&json!(-1)).is_err());
    assert!(codec(T::I256).encode(&json!("bad")).is_err());
    assert!(codec(T::U256).encode(&json!("-1")).is_err());
    assert_eq!(
        codec(T::U64)
            .encode(&json!("18446744073709551615"))
            .unwrap(),
        V::U64(u64::MAX)
    );
}

#[test]
fn typed_byte_lengths_on_write_and_read() {
    let c = codec(T::BytesN(ScSpecTypeBytesN { n: 2 }));
    assert!(c.encode(&json!([2])).is_err());
    assert!(c.encode(&json!(1)).is_err());
    assert!(c.decode(&v::bytes([0; 3]).unwrap()).is_err());
    assert!(codec(T::Bytes).encode(&json!([128, 256])).is_err());
    assert!(
        codec(T::Bytes)
            .decode(&V::String(Default::default()))
            .is_err()
    );
}

#[test]
fn text_from_binary_and_non_utf8_rejection() {
    let c = codec(T::String);
    let raw = c.encode(&json!([0xc3, 0xa9])).unwrap();
    assert_eq!(c.decode(&raw).unwrap(), "é");
    assert!(c.encode(&json!(false)).is_err());
    assert!(c.decode(&c.encode(&json!([0xfe])).unwrap()).is_err());
}

#[test]
fn typed_address_input_rejects_nonaddress_and_wrong_kind() {
    let c = codec(T::Address);
    assert!(c.encode(&json!(true)).is_err());
    assert!(c.encode(&json!("invalid")).is_err());
    assert!(
        c.encode(&json!(muxed_account(&account_id([4; 32]), 2).to_string()))
            .is_err()
    );
    assert!(
        c.decode(&V::Address(ScAddress::LiquidityPool(PoolId(Hash([0; 32])))))
            .is_err()
    );
    assert!(
        c.bind_native(&ScAddress::LiquidityPool(PoolId(Hash([0; 32]))))
            .is_err()
    );
}

#[test]
fn symbol_is_not_a_string() {
    let c = codec(T::Symbol);
    assert!(c.encode(&json!(1)).is_err());
    assert!(c.encode(&json!("not.valid")).is_err());
    assert!(c.decode(&v::string("word").unwrap()).is_err());
}

#[test]
fn boolean_and_void_check_types() {
    assert!(codec(T::Bool).encode(&json!(0)).is_err());
    assert!(codec(T::Bool).decode(&V::U32(1)).is_err());
    assert!(codec(T::Void).encode(&json!(false)).is_err());
    assert!(codec(T::Void).decode(&V::Bool(false)).is_err());
}

#[test]
fn vector_requires_array() {
    let c = codec(vector(T::U32));
    assert!(c.encode(&json!({})).is_err());
    assert!(c.decode(&V::Vec(None)).is_err());
}

#[test]
fn typed_map_requires_pairs() {
    let c = codec(map(T::Symbol, T::U32));
    assert!(c.encode(&json!("no")).is_err());
    assert!(c.encode(&json!([{}])).is_err());
    assert!(c.encode(&json!([["key"]])).is_err());
    assert!(c.encode(&json!([[2, 1]])).is_err());
    assert!(c.encode(&json!([["k", false]])).is_err());
    assert!(c.decode(&V::Map(None)).is_err());
    assert!(c.decode(&v::map([(V::Void, V::U32(1))]).unwrap()).is_err());
    assert!(
        c.decode(&v::map([(v::symbol("ok").unwrap(), V::Void)]).unwrap())
            .is_err()
    );
}

#[test]
fn option_accepts_absent_and_present() {
    let opt = codec(option(T::U32));
    assert_eq!(opt.encode(&Value::Null).unwrap(), V::Void);
    assert_eq!(opt.encode(&json!(5)).unwrap(), V::U32(5));
    assert_eq!(opt.decode(&V::U32(1)).unwrap(), 1);
}

#[test]
fn val_numeric_width_inference_matches_native_sdk() {
    let c = codec(T::Val);
    assert_eq!(c.encode(&json!(1)).unwrap(), V::U64(1));
    assert_eq!(c.encode(&json!(-1)).unwrap(), V::I64(-1));
    assert_eq!(c.encode(&json!(i128::MIN)).unwrap(), V::from(i128::MIN));
    assert_eq!(c.encode(&json!(u128::MAX)).unwrap(), V::from(u128::MAX));
    let p = Value::from_str(&v::U256::MAX.to_string()).unwrap();
    let n = Value::from_str(&v::I256::MIN.to_string()).unwrap();
    assert_eq!(c.encode(&p).unwrap(), v::U256::MAX.to_scval().unwrap());
    assert_eq!(c.encode(&n).unwrap(), v::I256::MIN.to_scval().unwrap());
}

#[test]
fn val_nested_projection() {
    let c = codec(T::Val);
    let data = json!([null,true,-5,[6],{"x":"y"}]);
    assert_eq!(c.decode(&c.encode(&data).unwrap()).unwrap(), data);
    let pairs = v::map([(V::I32(1), v::bytes([0, 1]).unwrap())]).unwrap();
    assert_eq!(c.decode(&pairs).unwrap(), json!([[1, [0, 1]]]));
    assert!(c.decode(&V::LedgerKeyContractInstance).is_err());
}

#[test]
fn val_generic_depth_bound() {
    let mut value = json!(true);
    for _ in 0..65 {
        value = json!({"x":value});
    }
    assert!(codec(T::Val).encode(&value).is_err());
}

#[test]
fn malformed_host_error_input() {
    let c = codec(T::Error);
    assert!(c.encode(&json!(null)).is_err());
    assert!(c.encode(&json!({"type":"sceContract"})).is_err());
    assert!(c.encode(&json!({"type":"sceStorage","code":42})).is_err());
    assert!(c.encode(&json!({"type":"bad","code":1})).is_err());
}

#[test]
fn wasm_vm_host_error() {
    assert_eq!(
        codec(T::Error)
            .encode(&json!({"type":"sceWasmVm","code":1}))
            .unwrap(),
        V::Error(E::WasmVm(C::IndexBounds))
    );
}

#[test]
fn context_host_error() {
    assert_eq!(
        codec(T::Error)
            .encode(&json!({"type":"sceContext","code":0}))
            .unwrap(),
        V::Error(E::Context(C::ArithDomain))
    );
}

#[test]
fn object_host_error() {
    assert_eq!(
        codec(T::Error)
            .encode(&json!({"type":"sceObject","code":2}))
            .unwrap(),
        V::Error(E::Object(C::InvalidInput))
    );
}

#[test]
fn crypto_host_error() {
    assert_eq!(
        codec(T::Error)
            .encode(&json!({"type":"sceCrypto","code":2}))
            .unwrap(),
        V::Error(E::Crypto(C::InvalidInput))
    );
}

#[test]
fn events_host_error() {
    assert_eq!(
        codec(T::Error)
            .encode(&json!({"type":"sceEvents","code":2}))
            .unwrap(),
        V::Error(E::Events(C::InvalidInput))
    );
}

#[test]
fn budget_host_error() {
    assert_eq!(
        codec(T::Error)
            .encode(&json!({"type":"sceBudget","code":5}))
            .unwrap(),
        V::Error(E::Budget(C::ExceededLimit))
    );
}

#[test]
fn value_host_error() {
    assert_eq!(
        codec(T::Error)
            .encode(&json!({"type":"sceValue","code":2}))
            .unwrap(),
        V::Error(E::Value(C::InvalidInput))
    );
}

#[test]
fn auth_host_error() {
    assert_eq!(
        codec(T::Error)
            .encode(&json!({"type":"sceAuth","code":6}))
            .unwrap(),
        V::Error(E::Auth(C::InvalidAction))
    );
}
#[test]
fn address_binding_keeps_original_native_value() {
    let raw = ScAddress::Account(account_id([0; 32]));
    let c = codec(T::Address);
    assert_eq!(c.bind_native(&raw).unwrap().raw(), &V::Address(raw));
}
