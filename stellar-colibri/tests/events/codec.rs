use super::{schemas::*, *};
use ScSpecTypeDef as T;
use stellar_colibri::{
    Spec,
    contract::events::*,
    spec::{map, option, result, tuple, user_type, vector},
};
fn spec() -> Spec {
    Spec::new([
        structure("Named", vec![("x", T::U32)]),
        structure("Tuple", vec![("0", T::U32)]),
        choice("Union", vec![T::U32]),
        code(),
        contract_error(),
    ])
}
fn udt(name: &str) -> T {
    user_type(name).unwrap()
}
fn list(items: Vec<ScVal>) -> ScVal {
    values::vector(items).unwrap()
}
fn fixed() -> T {
    T::BytesN(ScSpecTypeBytesN { n: 3 })
}

#[test]
fn exact_named_field() {
    let raw = values::record([("x", ScVal::U32(1))]).unwrap();
    validate_event_value(&spec(), &raw, &udt("Named")).unwrap()
}

#[test]
fn tuple_struct() {
    validate_event_value(&spec(), &list(vec![ScVal::U32(1)]), &udt("Tuple")).unwrap()
}

#[test]
fn unit_variant() {
    validate_event_value(&spec(), &list(vec![symbol("None")]), &udt("Union")).unwrap()
}

#[test]
fn tagged_payload() {
    validate_event_value(
        &spec(),
        &list(vec![symbol("Some"), ScVal::U32(1)]),
        &udt("Union"),
    )
    .unwrap()
}

#[test]
fn declared_status() {
    validate_event_value(&spec(), &ScVal::U32(10), &udt("Status")).unwrap()
}

#[test]
fn missing_struct_field() {
    assert!(
        validate_event_value(
            &spec(),
            &ScVal::Map(Some(Default::default())),
            &udt("Named")
        )
        .unwrap_err()
        .is(CEV_001)
    )
}

#[test]
fn unknown_struct_field() {
    let raw = values::record([("wrong", ScVal::U32(1))]).unwrap();
    assert!(
        validate_event_value(&spec(), &raw, &udt("Named"))
            .unwrap_err()
            .is(CEV_001)
    )
}

#[test]
fn scalar_is_not_a_struct() {
    assert!(
        validate_event_value(&spec(), &ScVal::U32(1), &udt("Named"))
            .unwrap_err()
            .is(CEV_001)
    )
}

#[test]
fn short_tuple() {
    assert!(
        validate_event_value(&spec(), &list(vec![]), &udt("Tuple"))
            .unwrap_err()
            .is(CEV_001)
    )
}

#[test]
fn absent_union_tag() {
    assert!(
        validate_event_value(&spec(), &list(vec![]), &udt("Union"))
            .unwrap_err()
            .is(CEV_001)
    )
}

#[test]
fn non_symbol_union_tag() {
    assert!(
        validate_event_value(&spec(), &list(vec![ScVal::U32(1)]), &udt("Union"))
            .unwrap_err()
            .is(CEV_001)
    )
}

#[test]
fn unknown_union_tag() {
    assert!(
        validate_event_value(&spec(), &list(vec![symbol("Unknown")]), &udt("Union"))
            .unwrap_err()
            .is(CEV_001)
    )
}

#[test]
fn missing_union_payload() {
    assert!(
        validate_event_value(&spec(), &list(vec![symbol("Some")]), &udt("Union"))
            .unwrap_err()
            .is(CEV_001)
    )
}

#[test]
fn unexpected_union_payload() {
    assert!(
        validate_event_value(
            &spec(),
            &list(vec![symbol("None"), ScVal::U32(1)]),
            &udt("Union")
        )
        .unwrap_err()
        .is(CEV_001)
    )
}

#[test]
fn symbol_is_not_an_enum_code() {
    assert!(
        validate_event_value(&spec(), &symbol("Ready"), &udt("Status"))
            .unwrap_err()
            .is(CEV_001)
    )
}

#[test]
fn unknown_enum_code() {
    assert!(
        validate_event_value(&spec(), &ScVal::U32(2), &udt("Status"))
            .unwrap_err()
            .is(CEV_001)
    )
}

#[test]
fn error_enum_outside_result() {
    assert!(
        validate_event_value(&spec(), &ScVal::U32(7), &udt("Failure"))
            .unwrap_err()
            .is(CEV_001)
    )
}

#[test]
fn present_optional() {
    validate_event_value(&spec(), &ScVal::U32(1), &option(T::U32)).unwrap()
}

#[test]
fn fixed_bytes() {
    validate_event_value(&spec(), &values::bytes([0; 3]).unwrap(), &fixed()).unwrap()
}

#[test]
fn result_ok() {
    validate_event_value(&spec(), &ScVal::U32(1), &result(T::U32, T::Error)).unwrap()
}

#[test]
fn result_error() {
    validate_event_value(
        &spec(),
        &ScVal::Error(ScError::Contract(1)),
        &result(T::U32, T::Error),
    )
    .unwrap()
}

#[test]
fn unsupported_type_discriminant_rejected_during_xdr_read() {
    assert!(wire::decode::<T>(&i32::MAX.to_be_bytes()).is_err())
}

#[test]
fn unknown_data_format_rejected_during_xdr_read() {
    assert!(wire::decode::<ScSpecEventDataFormat>(&i32::MAX.to_be_bytes()).is_err())
}

#[test]
fn vector_payload() {
    validate_event_value(&spec(), &list(vec![ScVal::U32(1)]), &vector(T::U32)).unwrap()
}

#[test]
fn tuple_payload() {
    validate_event_value(
        &spec(),
        &list(vec![ScVal::U32(1)]),
        &tuple(vec![T::U32]).unwrap(),
    )
    .unwrap()
}

#[test]
fn nested_map() {
    let m = ScVal::Map(Some(ScMap(
        vec![ScMapEntry {
            key: ScVal::U32(1),
            val: list(vec![]),
        }]
        .try_into()
        .unwrap(),
    )));
    validate_event_value(&spec(), &m, &map(T::U32, vector(T::U32))).unwrap()
}

#[test]
fn absent_optional() {
    validate_event_value(&spec(), &ScVal::Void, &option(T::U32)).unwrap()
}

#[test]
fn any_contract_value() {
    validate_event_value(&spec(), &symbol("anything"), &T::Val).unwrap()
}

#[test]
fn mismatched_tuple_length() {
    assert!(
        validate_event_value(&spec(), &list(vec![]), &tuple(vec![T::U32]).unwrap())
            .unwrap_err()
            .is(CEV_001)
    )
}

#[test]
fn null_vector() {
    assert!(
        validate_event_value(&spec(), &ScVal::Vec(None), &vector(T::U32))
            .unwrap_err()
            .is(CEV_001)
    )
}

#[test]
fn null_map() {
    assert!(
        validate_event_value(&spec(), &ScVal::Map(None), &map(T::U32, vector(T::U32)))
            .unwrap_err()
            .is(CEV_001)
    )
}

#[test]
fn nesting_bound() {
    let ty = (0..65).fold(T::U32, |t, _| option(t));
    assert!(
        validate_event_value(&spec(), &ScVal::U32(7), &ty)
            .unwrap_err()
            .is(CEV_001)
    )
}

#[test]
fn wrong_fixed_length() {
    assert!(
        validate_event_value(&spec(), &values::bytes([0; 2]).unwrap(), &fixed())
            .unwrap_err()
            .is(CEV_001)
    )
}
