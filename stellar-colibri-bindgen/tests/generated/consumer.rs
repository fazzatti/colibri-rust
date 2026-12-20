use super::*;
use mixed::types::{List, NetworkConfig, Pair};
use native::{
    Types,
    types::{Choice, NestedType, User},
};
use std::collections::BTreeMap;

fn user() -> User {
    User {
        id: 23,
        name: "Colibri 🐦".into(),
        tags: vec![Symbol::new("demo").unwrap()],
    }
}

#[tokio::test]
async fn files_without_conveniences() {
    let rpc = Rpc::new([simulate(ScVal::from(i128::MIN))]);
    let c = Types::from_id(rpc.client(), id()).unwrap();
    assert_eq!(c.i128(i128::MIN).read().await.unwrap(), i128::MIN);
    assert_eq!(c.into_contract().id().unwrap(), &id());
}

#[test]
fn constructor_only_package_without_conveniences() {
    use stellar_colibri::contract::ConstructorArgs;
    let c = constructor::ObjectClient::from_id(client(), id()).unwrap();
    assert!(constructor::constants::METHODS.is_empty());
    assert_eq!(c.spec().unwrap().functions().count(), 1);
    let options = constructor::ObjectClient::constructor(12).unwrap();
    assert_eq!(options.args, ConstructorArgs::Raw(vec![ScVal::U32(12)]));
    let input = constructor::methods::ConstructorArgs { initial_count: 12 };
    assert_eq!(input.options().unwrap(), options);
}

#[tokio::test]
async fn composed_optional_tuple_is_inferred_in_both_directions() {
    let value = Some((vec![4u32, 7, 11], Some(String::from("hello"))));
    let wire = value.to_scval().unwrap();
    let rpc = Rpc::new([simulate(wire.clone())]);
    let c = mixed::LocalSigner::from_id(rpc.client(), id()).unwrap();
    assert_eq!(
        c.composed(value.clone()).call().unwrap().args.as_slice(),
        [wire]
    );
    let decoded: Option<(Vec<u32>, Option<String>)> =
        c.composed(value.clone()).read().await.unwrap();
    assert_eq!(decoded, value);
}

#[tokio::test]
async fn absent_composed_input() {
    let rpc = Rpc::new([simulate(ScVal::Void)]);
    let c = mixed::LocalSigner::from_id(rpc.client(), id()).unwrap();
    assert_eq!(c.composed(None).read().await.unwrap(), None);
}

#[tokio::test]
async fn absent_nested_option_inside_composed_input() {
    let value = Some((vec![1_u32], None::<String>));
    let rpc = Rpc::new([simulate(value.to_scval().unwrap())]);
    let c = mixed::LocalSigner::from_id(rpc.client(), id()).unwrap();
    assert_eq!(c.composed(value.clone()).read().await.unwrap(), value);
}

#[test]
fn public_namespaces_disambiguate_library_and_generated_types() {
    let signer = mixed::colibri::LocalSigner::from_seed([3; 32]);
    let network = mixed::colibri::NetworkConfig::testnet();
    let generated = mixed::LocalSigner::from_id(Client::new(network).unwrap(), id()).unwrap();
    let args = generated.signer(NetworkConfig {}).call().unwrap().args;
    assert_eq!(args.as_slice(), [values::map([]).unwrap()]);
    assert_ne!(signer.public_key(), AccountId::default());
}

#[test]
fn reserved_names_keep_wire_identity() {
    let c = mixed::LocalSigner::from_id(client(), id()).unwrap();
    let method = c.type_(ScVal::I32(-7));
    assert_eq!(method.name(), "type");
    assert_eq!(method.call().unwrap().args.as_slice(), [ScVal::I32(-7)]);
}

#[test]
fn fungible_token_constructor_arguments() {
    let from = ScAddress::Contract(id());
    let owner = ScAddress::Account(AccountId::default());
    let options = token::Token::constructor(from.clone(), owner.clone()).unwrap();
    assert_eq!(
        options.args,
        stellar_colibri::contract::ConstructorArgs::Raw(vec![
            ScVal::Address(from),
            ScVal::Address(owner)
        ])
    );
    let c = token::Token::from_id(client(), id()).unwrap();
    assert_eq!(c.balance(ScAddress::Contract(id())).name(), "balance");
}

#[tokio::test]
async fn extension_token_uses_string_reference() {
    let rpc = Rpc::new([simulate(ScVal::Void)]);
    let c = sep41::Sep41Token::from_id(rpc.client(), id()).unwrap();
    let args = c
        .mint_with_reference(ScAddress::Contract(id()), 42, "abc".into())
        .call()
        .unwrap()
        .args;
    assert_eq!(
        args.as_slice(),
        [
            ScVal::Address(ScAddress::Contract(id())),
            ScVal::from(42_i128),
            values::string("abc").unwrap()
        ]
    );
    let (): () = c
        .mint_with_reference(ScAddress::Contract(id()), 42, "abc".into())
        .read()
        .await
        .unwrap();
}

#[test]
fn error_client_keeps_abi_error_codes() {
    let c = errors::Errors::from_id(client(), id()).unwrap();
    assert_eq!(
        c.trigger_by_code(265).call().unwrap().args.as_slice(),
        [ScVal::U32(265)]
    );
    assert_eq!(
        errors::constants::error_map().unwrap()[&265]
            .name
            .as_deref(),
        Some("TwoHundredSixtyFive")
    );
}

#[tokio::test]
async fn struct_values_and_primitive_inputs() {
    let rpc = Rpc::new([simulate(user().to_scval().unwrap())]);
    let c = Types::from_id(rpc.client(), id()).unwrap();
    let out = c.user(user()).read().await.unwrap();
    assert_eq!(out, user());
}

#[tokio::test]
async fn recursive_record_through_box() {
    let list = List {
        head: 1,
        tail: Some(Box::new(List {
            head: 2,
            tail: None,
        })),
    };
    let rpc = Rpc::new([simulate(list.to_scval().unwrap())]);
    let c = mixed::LocalSigner::from_id(rpc.client(), id()).unwrap();
    assert_eq!(c.next(Some(list.clone())).read().await.unwrap(), Some(list));
}

#[tokio::test]
async fn positional_record() {
    let pair = Pair(5, Symbol::new("v1").unwrap());
    let rpc = Rpc::new([simulate(pair.to_scval().unwrap())]);
    let c = mixed::LocalSigner::from_id(rpc.client(), id()).unwrap();
    assert_eq!(c.pair(pair.clone()).read().await.unwrap(), pair);
}

#[tokio::test]
async fn mixed_raw_and_native_values() {
    let values = vec![
        ScVal::U32(2),
        user().to_scval().unwrap(),
        Choice::Label("x".into()).to_scval().unwrap(),
    ];
    let rpc = Rpc::new([simulate(values.to_scval().unwrap())]);
    let c = Types::from_id(rpc.client(), id()).unwrap();
    assert_eq!(c.vec_any(values.clone()).read().await.unwrap(), values);
}

#[tokio::test]
async fn map_of_custom_values() {
    let users = BTreeMap::from([(ScAddress::Contract(id()), user())]);
    let rpc = Rpc::new([simulate(users.to_scval().unwrap())]);
    let c = Types::from_id(rpc.client(), id()).unwrap();
    assert_eq!(c.map_addr_user(users.clone()).read().await.unwrap(), users);
}

#[tokio::test]
async fn nested_type_does_not_need_boxes_in_vectors() {
    let value = NestedType {
        depth: 1,
        width: 2,
        nested: vec![NestedType {
            depth: 2,
            width: 0,
            nested: vec![],
        }],
    };
    let rpc = Rpc::new([simulate(value.to_scval().unwrap())]);
    let c = Types::from_id(rpc.client(), id()).unwrap();
    assert_eq!(c.nested_type(value.clone()).read().await.unwrap(), value);
}

#[tokio::test]
async fn union_count() {
    let rpc = Rpc::new([simulate(Choice::Count(8).to_scval().unwrap())]);
    let c = Types::from_id(rpc.client(), id()).unwrap();
    assert_eq!(
        c.choice(Choice::Count(8)).read().await.unwrap(),
        Choice::Count(8)
    );
}

#[tokio::test]
async fn unit_variant() {
    let rpc = Rpc::new([simulate(Choice::None.to_scval().unwrap())]);
    let c = Types::from_id(rpc.client(), id()).unwrap();
    assert_eq!(c.choice(Choice::None).read().await.unwrap(), Choice::None);
}

#[test]
fn unknown_variant_is_rejected() {
    let encoded = values::union("Unknown", vec![]).unwrap();
    assert!(Choice::from_scval(&encoded).is_err());
}

#[test]
fn generated_clients_named_like_template_symbols_construct_together() {
    use constructor::ObjectClient;
    use mixed::LocalSigner;
    let id = id();
    let rpc = Rpc::default();
    let object = ObjectClient::from_id(rpc.client(), id.clone()).unwrap();
    let signer = LocalSigner::from_id(rpc.client(), id.clone()).unwrap();
    assert_eq!(object.into_contract().id().unwrap(), &id);
    assert_eq!(signer.into_contract().id().unwrap(), &id);
    assert_eq!(
        signer_type_id(),
        std::any::TypeId::of::<stellar_colibri::LocalSigner>()
    );
    assert_ne!(std::any::TypeId::of::<LocalSigner>(), signer_type_id());
    fn signer_type_id() -> std::any::TypeId {
        std::any::TypeId::of::<mixed::colibri::LocalSigner>()
    }
}
