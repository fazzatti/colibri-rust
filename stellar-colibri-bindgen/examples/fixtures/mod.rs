//! Minimal schemas whose Rust representation is exercised in downstream code.
use ScSpecTypeDef as T;
use stellar_colibri::{
    Spec,
    spec::{option, tuple, user_type, vector},
    xdr::*,
};
fn method(name: &str, args: Vec<(&str, T)>, ret: Option<T>) -> ScSpecEntry {
    ScSpecEntry::FunctionV0(ScSpecFunctionV0 {
        name: name.try_into().unwrap(),
        inputs: args
            .into_iter()
            .map(|(name, type_)| ScSpecFunctionInputV0 {
                name: name.try_into().unwrap(),
                type_,
                ..Default::default()
            })
            .collect::<Vec<_>>()
            .try_into()
            .unwrap(),
        outputs: ret.into_iter().collect::<Vec<_>>().try_into().unwrap(),
        ..Default::default()
    })
}
fn record(name: &str, fields: Vec<(&str, T)>) -> ScSpecEntry {
    ScSpecEntry::UdtStructV0(ScSpecUdtStructV0 {
        name: name.try_into().unwrap(),
        fields: fields
            .into_iter()
            .map(|(name, type_)| ScSpecUdtStructFieldV0 {
                name: name.try_into().unwrap(),
                type_,
                ..Default::default()
            })
            .collect::<Vec<_>>()
            .try_into()
            .unwrap(),
        ..Default::default()
    })
}
pub fn constructor() -> Spec {
    Spec::new([method(
        "__constructor",
        vec![("initial_count", T::U32)],
        None,
    )])
}
pub fn mixed() -> Spec {
    let composed = option(tuple(vec![vector(T::U32), option(T::String)]).unwrap());
    let network = user_type("NetworkConfig").unwrap();
    let pair = user_type("Pair").unwrap();
    let next = option(user_type("List").unwrap());
    Spec::new([
        record("NetworkConfig", vec![]),
        record("Pair", vec![("0", T::U32), ("1", T::Symbol)]),
        record("List", vec![("head", T::U32), ("tail", next.clone())]),
        method("signer", vec![("config", network.clone())], Some(network)),
        method("pair", vec![("value", pair.clone())], Some(pair)),
        method(
            "composed",
            vec![("value", composed.clone())],
            Some(composed),
        ),
        method("next", vec![("item", next.clone())], Some(next)),
        method("type", vec![("match", T::Val)], Some(T::Val)),
    ])
}
