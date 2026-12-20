//! [`Client`] · [`NetworkConfig`] · [`TransactionConfig`] · [`Contract`] · [`RpcStreamer`] · [`error::codes`]
//!
#![doc = include_str!("../README.md")]
#![deny(missing_docs)]

pub use async_trait::async_trait;
pub use convee;
pub use stellar_xdr as xdr;
pub mod error;
pub use error::{ColibriError, ErrorCode, Result};

use sha2::{Digest, Sha256};

/// Calculate a SHA-256 digest, as used for network, transaction and contract IDs.
pub fn hash(data: impl AsRef<[u8]>) -> [u8; 32] {
    Sha256::digest(data).into()
}
mod kernel;
pub mod toid;
pub use toid::{Sep35OperationId, Toid};
pub mod network;
pub use network::{NetworkConfig, NetworkType};
pub mod strkey;
pub use strkey::{AccountId, Address, ContractId, MuxedAccount, StrKey, StrKeyType};
pub mod amount;
pub use amount::{Amount, from_decimals, to_decimals};
pub mod helpers;
pub mod wire;
pub use helpers::{calculate_contract_id, generate_random_salt};
pub mod memoize;
pub mod values;
pub use values::{Bytes, ScVal, SorobanValue, Symbol};
pub mod spec;
pub use spec::Spec;
pub mod signer;
pub use signer::{AuthEntrySigner, EnvelopeSigner, LocalSigner, MessageSigner};
pub mod account;
pub mod auth;
pub use account::{Account, NativeAccount};
pub mod http;
pub mod rpc;
pub use rpc::RpcClient;
pub mod client;
pub use client::Client;
pub mod ledger;
pub use ledger::LedgerEntries;
pub mod friendbot;
pub use friendbot::{Friendbot, initialize_with_friendbot};
pub mod resources;
pub use resources::TransactionResources;
pub mod transaction;
pub use transaction::{
    Assembly, TransactionBuilder, TransactionFee, TransactionPreconditions, assemble_transaction,
    build_transaction, wrap_fee_bump,
};
pub mod plugins;
pub mod processes;
pub use processes::{
    ClassicOutcome, SendOptions, Submission, parse_classic_transaction_outcome, send_transaction,
};
pub use processes::{
    LedgerValidity, Simulation, sign_auth_entries, sign_envelope, simulate_transaction,
};
pub mod pipelines;
pub mod steps;
pub use pipelines::{
    ClassicTransactionPipeline, InvokeContractPipeline, ReadFromContractInput,
    ReadFromContractPipeline, TransactionConfig, TransactionInput, TransactionPlugin,
};
pub use signer::Signers;
pub mod contract;
pub use contract::{
    BoundMethod, Contract, ContractCall, ContractSource, DeployOptions, Invocation, MethodInput,
    read_contract,
};
pub mod asset;
pub use asset::{Sep41TokenContract, StellarAssetContract};
pub use xdr::Asset;
pub mod claimable_balance;
pub use claimable_balance as predicates;
pub mod sponsorship;
pub use asset::{ClassicInvocation, StellarAsset};
pub use sponsorship::wrap_sponsorship;
pub mod markets;
pub use markets::{NativeLiquidityPool, Sdex, StellarPrice};
pub mod event;
pub use event::{Event, EventFilter, EventId, EventSchema, EventType};
pub mod ledger_parser;
pub use ledger_parser::{Ledger, LedgerOperation, LedgerTransaction};
pub mod interface;
pub use interface::{InterfaceAnalysis, StandardInspection, StandardProvider, standards};
pub mod sep1;
pub use sep1::StellarToml;
pub mod identicon;
pub use identicon::{Identicon, IdenticonOptions, identicon_svg};
pub mod streamer;
pub use streamer::{RpcStreamer, StreamedOperation, StreamedTransaction};
pub mod webauth;
pub use webauth::{ContractAuth, Sep10Client, Sep45Client, WebAuthClient, WebAuthToken};
pub mod validation;
