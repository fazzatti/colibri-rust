#![allow(dead_code)]
use stellar_colibri::xdr::{
    ScSpecEntry as Entry, ScSpecTypeDef as T, ScSpecUdtUnionCaseV0 as Case, *,
};
pub fn structure(name: &str, fields: Vec<(&str, T)>) -> Entry {
    let fields = fields
        .into_iter()
        .map(|(name, type_)| ScSpecUdtStructFieldV0 {
            name: name.try_into().unwrap(),
            type_,
            ..Default::default()
        })
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    Entry::UdtStructV0(ScSpecUdtStructV0 {
        name: name.try_into().unwrap(),
        fields,
        ..Default::default()
    })
}
pub fn choice(name: &str, types: Vec<T>) -> Entry {
    let cases = vec![
        Case::VoidV0(ScSpecUdtUnionCaseVoidV0 {
            name: "None".try_into().unwrap(),
            ..Default::default()
        }),
        Case::TupleV0(ScSpecUdtUnionCaseTupleV0 {
            name: "Some".try_into().unwrap(),
            type_: types.try_into().unwrap(),
            ..Default::default()
        }),
    ]
    .try_into()
    .unwrap();
    Entry::UdtUnionV0(ScSpecUdtUnionV0 {
        name: name.try_into().unwrap(),
        cases,
        ..Default::default()
    })
}
pub fn code() -> Entry {
    Entry::UdtEnumV0(ScSpecUdtEnumV0 {
        name: "Status".try_into().unwrap(),
        cases: vec![ScSpecUdtEnumCaseV0 {
            name: "Ready".try_into().unwrap(),
            value: 10,
            ..Default::default()
        }]
        .try_into()
        .unwrap(),
        ..Default::default()
    })
}
pub fn contract_error() -> Entry {
    Entry::UdtErrorEnumV0(ScSpecUdtErrorEnumV0 {
        name: "Failure".try_into().unwrap(),
        cases: vec![ScSpecUdtErrorEnumCaseV0 {
            name: "Denied".try_into().unwrap(),
            value: 7,
            ..Default::default()
        }]
        .try_into()
        .unwrap(),
        ..Default::default()
    })
}
pub fn method(name: &str, args: Vec<(&str, T)>, result: T) -> Entry {
    let inputs = args
        .into_iter()
        .map(|(name, type_)| ScSpecFunctionInputV0 {
            name: name.try_into().unwrap(),
            type_,
            ..Default::default()
        })
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    Entry::FunctionV0(ScSpecFunctionV0 {
        name: name.try_into().unwrap(),
        inputs,
        outputs: vec![result].try_into().unwrap(),
        ..Default::default()
    })
}

pub fn procedure(name: &str, args: Vec<(&str, T)>) -> Entry {
    let mut entry = method(name, args, T::Void);
    if let Entry::FunctionV0(f) = &mut entry {
        f.outputs = Default::default()
    }
    entry
}
