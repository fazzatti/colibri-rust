#[path = "../support/mod.rs"]
mod support;
use serde_json::{Value, json};
use stellar_colibri::{
    Client, LocalSigner, NativeAccount, NetworkConfig, Signers, Submission, TransactionConfig,
    TransactionInput, TransactionPlugin, async_trait,
    error::codes::*,
    pipelines::{connectors, *},
    plugins::*,
    signer::{self, AuthEntrySigner, EnvelopeSigner, RawSigner, Targeted},
    steps::SendTransactionInput,
    strkey::muxed_account,
    transaction as tx, wire,
    xdr::*,
};
use support::{Rpc, account, batch, meta, pending, transaction_response};
fn client() -> Client {
    Rpc::default().client()
}
fn user() -> LocalSigner {
    LocalSigner::from_seed([1; 32])
}
fn payer() -> LocalSigner {
    LocalSigner::from_seed([2; 32])
}
fn key(n: u8) -> LocalSigner {
    LocalSigner::from_seed([n; 32])
}
fn channel(n: u8) -> NativeAccount {
    key(n).into()
}
fn cfg() -> TransactionConfig {
    TransactionConfig::signed_by(&user()).sequence(7)
}
fn op(body: OperationBody) -> Operation {
    Operation {
        source_account: Some(user().public_key().into()),
        body,
    }
}
fn payment(to: impl Into<MuxedAccount>) -> Operation {
    op(OperationBody::Payment(PaymentOp {
        destination: to.into(),
        amount: 1,
        asset: Asset::Native,
    }))
}
fn input() -> TransactionInput {
    cfg().operation(payment(payer().public_key()))
}
fn tx() -> TransactionEnvelope {
    input().builder().build().unwrap()
}
fn signed() -> TransactionEnvelope {
    user().sign_envelope(&tx(), client().passphrase()).unwrap()
}
fn send(client: Client) -> SendTransactionInput {
    SendTransactionInput {
        transaction: signed(),
        client,
        options: Default::default(),
    }
}
fn confirmed() -> Value {
    transaction_response(
        &tx(),
        TransactionResultResult::TxSuccess(
            vec![OperationResult::OpInner(OperationResultTr::Payment(
                PaymentResult::Success,
            ))]
            .try_into()
            .unwrap(),
        ),
        meta(None),
    )
}
fn success_rpc() -> Rpc {
    Rpc::new([
        batch([account(key(3).public_key(), 99)]),
        pending(),
        confirmed(),
    ])
}
mod fee_bump;
mod lifecycle;
mod pool;
mod sep29;
mod tools;
