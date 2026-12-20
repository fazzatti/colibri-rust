use stellar_colibri::{
    SorobanValue,
    values::{self, EmptyTuple, RecordFields},
    xdr::*,
};

#[test]
fn missing_optional_is_none() {
    let raw = values::record([("id", ScVal::U32(3))]).unwrap();
    let fields = RecordFields::parse(&raw).unwrap();
    assert_eq!(fields.get::<Option<u32>>("missing").unwrap(), None);
    assert_eq!(fields.get::<u32>("id").unwrap(), 3);
    assert!(fields.get::<u32>("missing").is_err());
}

#[test]
fn rejects_non_symbol_extensions() {
    let value = values::map([(ScVal::U32(5), ScVal::Void)]).unwrap();
    assert!(RecordFields::parse(&value).is_err());
}

#[test]
fn rejects_non_canonical_native_symbols() {
    let value =
        values::map([(ScVal::Symbol("bad name".try_into().unwrap()), ScVal::Void)]).unwrap();
    assert!(RecordFields::parse(&value).is_err());
}

#[test]
fn requires_non_null_record_map() {
    assert!(RecordFields::parse(&ScVal::Map(None)).is_err());
}

#[test]
fn empty_tuple_has_distinct_abi_from_unit() {
    let value = EmptyTuple.to_scval().unwrap();
    assert_eq!(value, ScVal::Vec(Some(Default::default())));
    assert_eq!(EmptyTuple::from_scval(&value).unwrap(), EmptyTuple);
    assert!(EmptyTuple::from_scval(&ScVal::Void).is_err());
}
