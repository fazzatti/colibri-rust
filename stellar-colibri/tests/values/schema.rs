use super::schemas::*;
use serde_json::json;
use stellar_colibri::{
    error::codes::*,
    spec::*,
    values::{self as v, ScError, ScErrorCode, ScVal as V, SorobanValue},
    xdr::{self, ScSpecEntry as Entry, ScSpecTypeDef as T},
};
fn state() -> Entry {
    structure(
        "State",
        vec![
            ("b", T::U32),
            ("a", option(T::Bool)),
            ("c", option(T::String)),
        ],
    )
}
fn state_type() -> T {
    user_type("State").unwrap()
}
fn state_codec() -> Codec {
    Spec::new(vec![state()]).custom("State").unwrap()
}

#[test]
fn field_names_normalize_missing_optionals() {
    let raw = v::record([("b", V::U32(7))]).unwrap();
    assert_eq!(
        state_codec().decode(&raw).unwrap(),
        json!({"a":null,"b":7,"c":null})
    );
}

#[test]
fn rejects_required_mismatch_and_unordered_keys() {
    let codec = state_codec();
    assert!(codec.decode(&v::map([]).unwrap()).is_err());
    assert!(
        codec
            .decode(&v::record([("b", V::I32(7))]).unwrap())
            .is_err()
    );
    assert!(codec.decode(&V::Vec(None)).is_err());
    let bad = xdr::ScMapEntry {
        key: v::symbol("b").unwrap(),
        val: V::U32(7),
    };
    let duplicate = V::Map(Some(xdr::ScMap(
        vec![bad.clone(), bad.clone()].try_into().unwrap(),
    )));
    assert!(codec.decode(&duplicate).is_err());
    let unordered = V::Map(Some(xdr::ScMap(
        vec![
            bad,
            xdr::ScMapEntry {
                key: v::symbol("a").unwrap(),
                val: V::Void,
            },
        ]
        .try_into()
        .unwrap(),
    )));
    assert!(codec.decode(&unordered).is_err());
}

#[test]
fn inserts_void_on_encode_and_rejects_unknown_fields() {
    let codec = state_codec();
    let encoded = codec.encode(&json!({"b":7})).unwrap();
    assert_eq!(
        encoded,
        v::record([("a", V::Void), ("b", V::U32(7)), ("c", V::Void)]).unwrap()
    );
    assert!(codec.encode(&json!({"b":7,"d":0})).is_err());
    assert!(codec.encode(&json!({})).is_err());
    assert!(codec.encode(&json!([7])).is_err());
}

#[test]
fn nested_state_evolves_in_options_unions_maps_and_results() {
    let spec = Spec::new(vec![
        state(),
        choice("Wrapper", vec![state_type()]),
        method("result", vec![], result(state_type(), T::Error)),
    ]);
    let raw = v::record([("b", V::U32(7))]).unwrap();
    let expected = json!({"a":null,"b":7,"c":null});
    assert_eq!(
        spec.codec(&option(state_type()))
            .unwrap()
            .decode(&raw)
            .unwrap(),
        expected
    );
    assert_eq!(
        spec.custom("Wrapper")
            .unwrap()
            .decode(&v::union("Some", vec![raw.clone()]).unwrap())
            .unwrap(),
        json!({"tag":"Some","values":[expected]})
    );
    let map_ty = map(T::I32, state_type());
    assert_eq!(
        spec.codec(&map_ty)
            .unwrap()
            .decode(&v::map([(V::I32(1), raw.clone())]).unwrap())
            .unwrap(),
        json!([[1, expected]])
    );
    assert_eq!(
        spec.decode_result("result", &raw).unwrap(),
        json!({"ok":expected})
    );
}

#[test]
fn sorts_typed_map_arguments_before_submission() {
    let m = map(T::I32, state_type());
    let spec = Spec::new(vec![state(), method("save", vec![("value", m)], T::Void)]);
    let data = json!({"value":[[10,{"b":1}],[9,{"b":2}]]});
    let raw = spec.encode_arguments("save", &data).unwrap();
    assert_eq!(v::parse_entries(&raw[0]).unwrap()[0].key, V::I32(9));
    assert_eq!(data["value"][0][0], 10);
    assert!(
        spec.encode_arguments("save", &json!({"value":[[9,{"b":1}],[9,{"b":2}]]}))
            .is_err()
    );
}

#[test]
fn strict_policy_and_evolution_are_distinct() {
    let raw = v::record([("b", V::U32(2)), ("added", V::Void)]).unwrap();
    let codec = state_codec();
    assert!(codec.decode(&raw).is_ok());
    let strict = codec.with_struct_fields(StructFields::Strict);
    assert!(strict.decode(&raw).is_err());
    assert!(
        strict
            .decode(&strict.encode(&json!({"b":7})).unwrap())
            .is_ok()
    );
}

#[test]
fn nested_struct_tuple_enforces_arity() {
    let ty = tuple(vec![vector(state_type()), T::Bool]).unwrap();
    let codec = Spec::new(vec![state()]).codec(&ty).unwrap();
    let data = json!([[{"b":1}],true]);
    let raw = codec.encode(&data).unwrap();
    assert_eq!(
        codec.decode(&raw).unwrap(),
        json!([[{"b":1,"a":null,"c":null}],true])
    );
    assert!(codec.encode(&json!([[]])).is_err());
    assert!(codec.decode(&v::vector(vec![]).unwrap()).is_err());
    assert!(codec.decode(&V::Void).is_err());
    assert!(codec.encode(&json!({})).is_err());
}

#[test]
fn host_order_handles_utf8_nested_bytes_and_mixed_val_arms() {
    let spec = Spec::default();
    let codec = spec.codec(&map(T::String, T::U32)).unwrap();
    let ordered = codec.encode(&json!([["é", 1], ["abc", 2]])).unwrap();
    assert_eq!(
        v::parse_entries(&ordered).unwrap()[0].key,
        v::string("abc").unwrap()
    );
    let nested = spec.codec(&map(vector(T::Bytes), T::U32)).unwrap();
    let bytes = nested
        .encode(&json!([[[[255]], 1], [[[0, 1]], 2]]))
        .unwrap();
    assert_eq!(
        nested.decode(&bytes).unwrap(),
        json!([[[[0, 1]], 2], [[[255]], 1]])
    );
    let mixed = spec.codec(&map(T::Val, T::U32)).unwrap();
    let raw = mixed.encode(&json!([["z", 2], [true, 3], [2, 1]])).unwrap();
    assert_eq!(
        mixed.decode(&raw).unwrap(),
        json!([[true, 3], [2, 1], ["z", 2]])
    );
}

#[test]
fn numeric_enum_and_tuple_struct_are_not_maps() {
    let spec = Spec::new(vec![
        code(),
        contract_error(),
        structure(
            "Pair",
            vec![("0", T::String), ("1", user_type("Status").unwrap())],
        ),
    ]);
    let pair = spec.custom("Pair").unwrap();
    let data = json!(["hello", 10]);
    let raw = pair.encode(&data).unwrap();
    assert_eq!(v::vector_ref(&raw).unwrap()[1], V::U32(10));
    assert_eq!(pair.decode(&raw).unwrap(), data);
    let fail = spec.custom("Failure").unwrap();
    assert_eq!(fail.encode(&json!(7)).unwrap(), V::U32(7));
    assert_eq!(fail.decode(&V::U32(7)).unwrap(), 7);
    assert!(fail.encode(&json!(9)).is_err());
    assert!(fail.decode(&V::I32(7)).is_err());
}

#[test]
fn recursive_union_dispatches_finite_value() {
    let spec = Spec::new(vec![choice(
        "Chain",
        vec![T::U32, user_type("Chain").unwrap()],
    )]);
    let c = spec.custom("Chain").unwrap();
    let content = json!({"tag":"Some","values":[1,{"tag":"Some","values":[2,{"tag":"None"}]}]});
    assert_eq!(c.decode(&c.encode(&content).unwrap()).unwrap(), content);
}

#[test]
fn method_arguments_follow_abi_order() {
    let spec = Spec::new(vec![method(
        "put",
        vec![("z", T::Bool), ("a", T::U32)],
        T::Bool,
    )]);
    let raw = spec
        .encode_arguments("put", &json!({"a":7,"z":true}))
        .unwrap();
    assert_eq!(raw, vec![V::Bool(true), V::U32(7)]);
    spec.validate_arguments("put", &raw).unwrap();
    assert!(spec.validate_arguments("put", &[]).is_err());
    assert!(
        spec.validate_arguments("put", &[V::Void, V::U32(7)])
            .is_err()
    );
    assert!(spec.encode_arguments("put", &json!({"a":7})).is_err());
    assert!(spec.encode_arguments("put", &json!(1)).is_err());
}

#[test]
fn optional_map_nested_contract_errors() {
    let ty = option(map(
        T::U32,
        tuple(vec![T::Error, user_type("Failure").unwrap()]).unwrap(),
    ));
    let codec = Spec::new(vec![contract_error()]).codec(&ty).unwrap();
    let input = json!([[2,[{"type":"sceContract","code":123},7]]]);
    assert_eq!(codec.decode(&codec.encode(&input).unwrap()).unwrap(), input);
}

#[test]
fn recursive_optional_records() {
    let spec = Spec::new(vec![structure(
        "Next",
        vec![("next", option(user_type("Next").unwrap()))],
    )]);
    let c = spec.custom("Next").unwrap();
    let data = json!({"next":{"next":null}});
    assert_eq!(c.decode(&c.encode(&data).unwrap()).unwrap(), data);
}

#[test]
fn wrapped_values_have_abi_identity() {
    let a = Spec::new(vec![state()]).custom("State").unwrap();
    let b = Spec::new(vec![structure("State", vec![("b", T::I32)])])
        .custom("State")
        .unwrap();
    let value = a.bind(&json!({"b":1})).unwrap();
    assert_eq!(a.accept(&value).unwrap(), value.raw());
    assert!(b.accept(&value).unwrap_err().is(SV_002));
    assert_eq!(a.identity(), value.identity());
    assert_eq!(value.clone().into_raw(), *value.raw());
}

#[test]
fn results_extend_error_and_enum_codecs() {
    let spec = Spec::new(vec![contract_error()]);
    let codec = spec
        .codec(&result(T::Bool, user_type("Failure").unwrap()))
        .unwrap();
    let raw = codec.encode(&json!({"error":7})).unwrap();
    assert_eq!(raw, V::Error(ScError::Contract(7)));
    assert_eq!(codec.decode(&raw).unwrap(), json!({"error":7}));
    assert_eq!(codec.encode(&json!({"ok":true})).unwrap(), V::Bool(true));
    assert!(
        codec
            .decode(&V::Error(ScError::Storage(ScErrorCode::InvalidInput)))
            .is_err()
    );
    assert!(codec.encode(&json!({"error":7,"ok":false})).is_err());
    let host = spec.codec(&result(T::Void, T::Error)).unwrap();
    let error = json!({"error":{"type":"sceStorage","code":3}});
    assert_eq!(host.decode(&host.encode(&error).unwrap()).unwrap(), error);
}

#[test]
fn structurally_valid_record_names() {
    let s = Spec::new(vec![structure("Name", vec![("__proto__", T::String)])]);
    let c = s.custom("Name").unwrap();
    let data = json!({"__proto__":"legitimate"});
    assert_eq!(c.decode(&c.encode(&data).unwrap()).unwrap(), data);
}

#[test]
fn custom_union_exact_symbols() {
    let u = Spec::new(vec![choice("Choice", vec![T::Symbol])])
        .custom("Choice")
        .unwrap();
    assert_eq!(
        u.encode(&json!({"tag":"Some","values":["ok"]})).unwrap(),
        v::union("Some", vec![v::symbol("ok").unwrap()]).unwrap()
    );
    assert_eq!(
        u.encode(&json!({"tag":"None"})).unwrap(),
        v::vector(vec![v::symbol("None").unwrap()]).unwrap()
    );
}

#[test]
fn transitive_identity_snapshot() {
    let deps = structure("Outer", vec![("value", option(state_type()))]);
    let mut source = vec![state(), deps.clone()];
    let first = Spec::new(source.clone()).custom("Outer").unwrap();
    source[0] = structure("State", vec![("changed", T::String)]);
    let next = Spec::new(source).custom("Outer").unwrap();
    let omitted = first.bind(&json!({})).unwrap();
    assert!(next.accept(&omitted).is_err());
    assert_eq!(first.ty(), &user_type("Outer").unwrap());
}

#[test]
fn identities_include_nested_option_vector_map_tuple_and_result() {
    let fields = tuple(vec![
        option(state_type()),
        map(T::String, state_type()),
        vector(state_type()),
        result(T::Void, state_type()),
    ])
    .unwrap();
    let original = Spec::new(vec![state()]).codec(&fields).unwrap();
    let changed = Spec::new(vec![structure("State", vec![])])
        .codec(&fields)
        .unwrap();
    let empty = original.bind(&json!([null,[],[],{"ok":null}])).unwrap();
    assert!(changed.accept(&empty).is_err());
    assert!(Spec::default().codec(&fields).is_err());
}

#[test]
fn rejects_invalid_union_shapes() {
    let u = Spec::new(vec![choice("U", vec![T::String])])
        .custom("U")
        .unwrap();
    assert!(u.encode(&json!({"tag":"None","values":[]})).is_err());
    assert!(u.encode(&json!({"tag":"Some"})).is_err());
    assert!(u.encode(&json!({"tag":"X"})).is_err());
    assert!(u.encode(&json!({})).is_err());
    assert!(u.encode(&json!({"tag":"Some","values":[]})).is_err());
    assert!(u.decode(&V::Void).is_err());
    assert!(u.decode(&v::union("X", vec![]).unwrap()).is_err());
    assert!(u.decode(&v::union("None", vec![V::Void]).unwrap()).is_err());
}

#[test]
fn numeric_enum_checks_membership() {
    let spec = Spec::new(vec![code()]);
    let status = spec.custom("Status").unwrap();
    assert_eq!(status.encode(&json!(10)).unwrap(), V::U32(10));
    assert!(status.decode(&V::U32(11)).is_err());
    assert!(status.encode(&json!("Ready")).is_err());
}

#[test]
fn custom_schema_can_bind_native_value() {
    let codec = Spec::default().codec(&vector(T::Bool)).unwrap();
    let v = codec.bind_native(&vec![true, false]).unwrap();
    assert_eq!(
        codec.accept(&v).unwrap(),
        &vec![true, false].to_scval().unwrap()
    );
    assert!(codec.bind_native(&1u64).is_err());
}

#[test]
fn unknown_function_diagnostics() {
    let spec = Spec::default();
    assert!(spec.validate_arguments("bad", &[]).is_err());
    assert!(spec.encode_arguments("bad", &json!({})).is_err());
    assert!(spec.decode_result("bad", &V::Void).is_err());
}

#[test]
fn unknown_nested_type_diagnostics() {
    let spec = Spec::new(vec![method(
        "broken",
        vec![("a", state_type())],
        state_type(),
    )]);
    assert!(spec.validate_arguments("broken", &[V::Void]).is_err());
    assert!(spec.encode_arguments("broken", &json!({"a":0})).is_err());
    assert!(spec.decode_result("broken", &V::Void).is_err());
}

#[test]
fn refuses_duplicate_type() {
    assert!(Spec::new(vec![state(), state()]).custom("State").is_err());
}

#[test]
fn rejects_unrepresentable_names_and_arity() {
    assert!(Spec::default().custom(&"a".repeat(1025)).is_err());
    assert!(tuple(vec![T::Bool; 13]).is_err());
}

#[test]
fn duplicate_fields_are_schema_errors() {
    let c = Spec::new(vec![structure(
        "Broken",
        vec![("a", T::Bool), ("a", T::U32)],
    )])
    .custom("Broken")
    .unwrap();
    assert!(c.encode(&json!({})).unwrap_err().is(SV_003));
    assert!(c.decode(&V::Void).unwrap_err().is(SV_003));
}

#[test]
fn tuple_fields_require_contiguous_positions() {
    let c = Spec::new(vec![structure("Broken", vec![("1", T::Bool)])])
        .custom("Broken")
        .unwrap();
    assert!(c.encode(&json!([true])).unwrap_err().is(SV_003));
    assert!(c.decode(&V::Void).unwrap_err().is(SV_003));
}

#[test]
fn tuple_struct_shape_errors() {
    let c = Spec::new(vec![structure("Pair", vec![("0", T::Bool), ("1", T::U32)])])
        .custom("Pair")
        .unwrap();
    assert!(c.encode(&json!({})).is_err());
    assert!(c.encode(&json!([true])).is_err());
    assert!(c.decode(&V::Void).is_err());
}

#[test]
fn record_requires_symbol_keys() {
    assert!(
        state_codec()
            .decode(&v::map([(v::string("b").unwrap(), V::U32(2))]).unwrap())
            .is_err()
    );
}

#[test]
fn decorated_types_ignore_documentation_differences() {
    let mut decorated = state();
    if let Entry::UdtStructV0(s) = &mut decorated {
        s.doc = "updated".try_into().unwrap();
    }
    assert_eq!(
        Spec::new(vec![decorated])
            .custom("State")
            .unwrap()
            .identity(),
        state_codec().identity()
    );
}

#[test]
fn recursive_custom_type_has_depth_bound() {
    let codec = Spec::new(vec![choice("Chain", vec![user_type("Chain").unwrap()])])
        .custom("Chain")
        .unwrap();
    let mut value = json!({"tag":"None"});
    let mut raw = v::union("None", vec![]).unwrap();
    for _ in 0..65 {
        value = json!({"tag":"Some","values":[value]});
        raw = v::union("Some", vec![raw]).unwrap();
    }
    assert!(codec.encode(&value).is_err());
    assert!(codec.decode(&raw).is_err());
}
#[test]
fn normalization_discards_function_and_event_docs() {
    let function = method("read", vec![("a", T::U32)], T::Bool);
    assert_eq!(normalized_entry(&function), function);
    assert!(enum_name(&function, 10).is_none());
    let event = Entry::EventV0(xdr::ScSpecEventV0 {
        doc: "details".try_into().unwrap(),
        params: vec![xdr::ScSpecEventParamV0 {
            doc: "parameter".try_into().unwrap(),
            ..Default::default()
        }]
        .try_into()
        .unwrap(),
        ..Default::default()
    });
    assert_ne!(normalized_entry(&event), event);
}

#[test]
fn empty_name_does_not_make_tuple_struct() {
    let schema = Spec::new(vec![structure("Empty", vec![("", T::U32)])]);
    let c = schema.custom("Empty").unwrap();
    assert_eq!(
        c.decode(&c.encode(&json!({"":1})).unwrap()).unwrap(),
        json!({"":1})
    );
}

#[test]
fn excessive_wire_depth_of_root_type_fails() {
    let mut t = T::U32;
    for _ in 0..60 {
        t = option(t);
    }
    assert!(Spec::default().codec(&t).is_err());
}

#[test]
fn excessive_wire_depth_of_referenced_type_fails() {
    let mut t = T::Bool;
    for _ in 0..60 {
        t = vector(t);
    }
    let spec = Spec::new(vec![structure("Deep", vec![("x", t)])]);
    assert!(spec.custom("Deep").is_err());
}
