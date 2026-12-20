use std::sync::Arc;
use stellar_colibri::{
    LocalSigner, NativeAccount, Result, async_trait, auth, error::codes::*, network::TESTNET,
    signer::*, strkey::*, values, wire, xdr::*,
};

fn local() -> LocalSigner {
    LocalSigner::from_seed([1; 32])
}
fn oracle(key: &str) -> String {
    let data: serde_json::Value = serde_json::from_str(include_str!("signers.json")).unwrap();
    data[key].as_str().unwrap().to_string()
}
fn tx() -> TransactionEnvelope {
    wire::from_base64(oracle("transaction")).unwrap()
}
fn contract() -> ScAddress {
    ScAddress::Contract(ContractId(Hash([0; 32])))
}
fn entry() -> SorobanAuthorizationEntry {
    SorobanAuthorizationEntry {
        credentials: SorobanCredentials::Address(SorobanAddressCredentials {
            address: local().address(),
            nonce: 7,
            signature_expiration_ledger: 0,
            signature: values::vector(vec![]).unwrap(),
        }),
        root_invocation: auth::InvocationParams::new(contract(), "noop", vec![])
            .unwrap()
            .try_into()
            .unwrap(),
    }
}
fn v2() -> SorobanAuthorizationEntry {
    let mut e = entry();
    e.credentials = SorobanCredentials::AddressV2(auth::address_credentials(&e).unwrap().clone());
    e
}
fn tree() -> DelegatedSigner {
    let child = LocalSigner::from_seed([2; 32]);
    let grandchild = LocalSigner::from_seed([3; 32]);
    DelegatedSigner::new(local().address())
        .with_signer(local())
        .with_delegates(vec![
            DelegatedSigner::new(child.address())
                .with_signer(child)
                .with_delegates(vec![
                    DelegatedSigner::new(grandchild.address()).with_signer(grandchild),
                ])
                .unwrap(),
        ])
        .unwrap()
}
fn hosted(auth: Vec<SorobanAuthorizationEntry>) -> Operation {
    Operation {
        source_account: None,
        body: OperationBody::InvokeHostFunction(InvokeHostFunctionOp {
            auth: auth.try_into().unwrap(),
            ..Default::default()
        }),
    }
}
mod account;
mod account_view;
mod auth_process;
mod delegation;
mod entries;
mod entry_xdr;
mod envelope_requirements;
mod envelope_signing;
mod local_keys;
mod other_keys;
mod requirements;
#[path = "../support/mod.rs"]
mod support;
