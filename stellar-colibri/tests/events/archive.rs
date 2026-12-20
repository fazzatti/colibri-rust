use super::*;
use serde_json::Value;
const LEDGER: &str =
    include_str!("../../../verification/fixtures/ledgers/xdr_lcm-v2_60044284.json");
const XLM: &str = "CAS3J7GYLGXMF6TDJBBYYSE3HQ6BBSMLNUQ34T6TZMYMW2EVH34XOWMA";
fn fixture() -> LedgerCloseMeta {
    let entry: Value = serde_json::from_str(LEDGER).unwrap();
    wire::from_base64(entry["metadataXdr"].as_str().unwrap()).unwrap()
}
fn filter() -> EventFilter {
    EventFilter::new()
        .contract(XLM.parse().unwrap())
        .of_type(EventType::Contract)
        .topic(sac::TransferEvent::to_topic_filter(&[]).unwrap())
}

#[tokio::test]
async fn native_transfers_from_mainnet() {
    let mut found = Vec::new();
    parse_events_from_ledger_close_meta(&fixture(), &[filter()], |e| {
        found.push(e);
        std::future::ready(Ok(()))
    })
    .await
    .unwrap();
    assert_eq!(found.len(), 45);
    assert!(
        found
            .iter()
            .all(|e| e.ledger == 60_044_284 && sac::TransferEvent::is(e))
    );
    assert!(found.iter().any(|e| {
        sac::TransferEvent::from_event(e)
            .unwrap()
            .to_muxed_id
            .is_some()
    }))
}

#[test]
fn mainnet_muxed_amount() {
    let ledger = fixture();
    let found = ledger_events(&ledger, &[filter()])
        .unwrap()
        .map(|e| sac::TransferEvent::from_event(&e.unwrap()).unwrap())
        .find(|transfer| transfer.to_muxed_id.is_some())
        .unwrap();
    assert!(found.amount > 0);
    assert_eq!(found.asset().unwrap(), Asset::Native)
}

#[test]
fn mainnet_simple_and_muxed() {
    let ledger = fixture();
    let mut simple = 0;
    let mut muxed = 0;
    for event in ledger_events(&ledger, &[filter()]).unwrap() {
        let event = event.unwrap();
        let transfer = sac::TransferEvent::from_event(&event).unwrap();
        if transfer.to_muxed_id.is_some() {
            muxed += 1
        } else {
            simple += 1
        }
    }
    assert!(muxed > 0);
    assert!(simple > 0);
    assert_eq!(simple + muxed, 45)
}
