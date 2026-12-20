use serde_json::json;
use stellar_colibri::{
    ErrorCode, LocalSigner, SorobanValue, Toid,
    error::codes::*,
    event::*,
    values::{self, Parsed},
    wire,
    xdr::*,
};
fn id() -> ContractId {
    ContractId(Hash([11; 32]))
}
fn other() -> ContractId {
    ContractId(Hash([12; 32]))
}
fn account() -> AccountId {
    LocalSigner::from_seed([2; 32]).public_key()
}
fn address() -> ScVal {
    ScVal::Address(ScAddress::Account(account()))
}
fn contract() -> ScVal {
    ScVal::Address(ScAddress::Contract(id()))
}
fn symbol(s: &str) -> ScVal {
    values::symbol(s).unwrap()
}
fn string(s: &str) -> ScVal {
    values::string(s).unwrap()
}
fn event(topics: Vec<ScVal>, value: ScVal) -> Event {
    Event {
        id: EventId::from_parts(4001, 3, 1, 1).unwrap(),
        event_type: EventType::Contract,
        ledger: 4001,
        ledger_closed_at: "1721910531".into(),
        transaction_index: 3,
        operation_index: 1,
        in_successful_contract_call: Some(true),
        tx_hash: "ab".repeat(32),
        contract_id: Some(id()),
        scval_topics: topics,
        scval_value: value,
    }
}
fn updated() -> Event {
    event(
        vec![symbol("update"), address(), ScVal::Bool(true)],
        ScVal::U32(5),
    )
}
fn response() -> EventResponse {
    let event = updated();
    EventResponse {
        id: event.id.to_string(),
        event_type: "contract".into(),
        ledger: event.ledger,
        ledger_closed_at: event.ledger_closed_at,
        transaction_index: event.transaction_index,
        operation_index: event.operation_index,
        in_successful_contract_call: event.in_successful_contract_call,
        tx_hash: event.tx_hash,
        contract_id: Some(id().to_string()),
        topic: event
            .scval_topics
            .iter()
            .map(|v| wire::base64(v).unwrap())
            .collect(),
        value: wire::base64(&event.scval_value).unwrap(),
    }
}
fn payload(topics: Vec<ScVal>, data: ScVal) -> ContractEvent {
    ContractEvent {
        contract_id: Some(id()),
        type_: ContractEventType::Contract,
        body: ContractEventBody::V0(ContractEventV0 {
            topics: topics.try_into().unwrap(),
            data,
        }),
        ext: ExtensionPoint::V0,
    }
}
fn deep() -> ScVal {
    (0..90).fold(ScVal::Void, |v, _| values::vector(vec![v]).unwrap())
}
mod archive;
mod filter;
mod ids;
mod ledger;
mod raw;
mod schema;
fn amount() -> ScVal {
    ScVal::from(1_000_000i128)
}
fn mixed() -> ScVal {
    values::record([("amount", amount()), ("to_muxed_id", ScVal::U64(42))]).unwrap()
}
fn approval() -> ScVal {
    values::vector(vec![amount(), ScVal::U32(550)]).unwrap()
}
fn amount_map() -> ScVal {
    values::record([("amount", amount())]).unwrap()
}
mod codec;
mod declared;
mod payload;
mod sac_cases;
#[path = "../support/schemas.rs"]
mod schemas;
mod sep41_cases;
