use super::*;
use std::future::Future;

/// Identify version-one close metadata without decoding its events.
pub fn is_ledger_close_meta_v1(meta: &LedgerCloseMeta) -> bool {
    matches!(meta, LedgerCloseMeta::V1(_))
}
/// Identify version-two close metadata without decoding its events.
pub fn is_ledger_close_meta_v2(meta: &LedgerCloseMeta) -> bool {
    matches!(meta, LedgerCloseMeta::V2(_))
}
/// Preserve unsupported-version diagnostics before passing bytes to the generated decoder.
pub fn decode_event_ledger(bytes: &[u8]) -> Result<LedgerCloseMeta> {
    let raw = bytes.first_chunk::<4>().ok_or_else(|| EVP_001.failure())?;
    let version = i32::from_be_bytes(*raw);
    if !matches!(version, 1 | 2) {
        return Err(EVP_002.data(json!({"version":version})));
    }
    wire::decode(bytes).map_err(|e| EVP_001.caused_by(e))
}

type Row<'a> = (&'a TransactionResultPair, &'a TransactionMeta);
type Rows<'a> = Box<dyn Iterator<Item = Row<'a>> + Send + 'a>;
fn rows(meta: &LedgerCloseMeta) -> Result<(&LedgerHeader, Rows<'_>)> {
    match meta {
        LedgerCloseMeta::V0(_) => Err(EVP_002.data(json!({"version":0}))),
        LedgerCloseMeta::V1(v) => Ok((
            &v.ledger_header.header,
            Box::new(
                v.tx_processing
                    .iter()
                    .map(|item| (&item.result, &item.tx_apply_processing)),
            ),
        )),
        LedgerCloseMeta::V2(v) => Ok((
            &v.ledger_header.header,
            Box::new(
                v.tx_processing
                    .iter()
                    .map(|item| (&item.result, &item.tx_apply_processing)),
            ),
        )),
    }
}
#[derive(Clone, Copy)]
struct Record<'a> {
    header: &'a LedgerHeader,
    result: &'a TransactionResultPair,
    tx: u32,
}
impl Record<'_> {
    fn event(
        &self,
        op: u32,
        number: i64,
        raw: &ContractEvent,
        filters: &[EventFilter],
    ) -> Result<Option<Event>> {
        let event_type = raw.type_.try_into()?;
        if !is_included_in_filters(
            filters,
            Some(event_type),
            raw.contract_id.as_ref(),
            Some(raw.scval_topics()),
        )? {
            return Ok(None);
        }
        let id = EventId::from_parts(self.header.ledger_seq, self.tx, op, number)?;
        let in_successful_contract_call = matches!(
            self.result.result.result,
            TransactionResultResult::TxSuccess(_)
                | TransactionResultResult::TxFeeBumpInnerSuccess(_)
        );
        Ok(Some(Event {
            id,
            event_type,
            ledger: self.header.ledger_seq,
            ledger_closed_at: self.header.scp_value.close_time.0.to_string(),
            transaction_index: self.tx,
            operation_index: op,
            in_successful_contract_call: Some(in_successful_contract_call),
            tx_hash: hex::encode(self.result.transaction_hash.0),
            contract_id: raw.contract_id.clone(),
            scval_topics: raw.scval_topics().to_vec(),
            scval_value: raw.scval_value().clone(),
        }))
    }
}
type Events<'a> = Box<dyn Iterator<Item = Result<Event>> + Send + 'a>;
fn operation_events<'a>(
    record: Record<'a>,
    meta: &'a TransactionMeta,
    filters: &'a [EventFilter],
) -> Events<'a> {
    let TransactionMeta::V4(meta) = meta else {
        return Box::new(std::iter::once(Err(
            EVP_003.data(json!({"version":meta.discriminant()}))
        )));
    };
    Box::new(
        meta.operations
            .iter()
            .enumerate()
            .flat_map(move |(op, operation)| {
                operation
                    .events
                    .iter()
                    .enumerate()
                    .filter_map(move |(n, raw)| {
                        record
                            .event(op as u32 + 1, n as i64 + 1, raw, filters)
                            .transpose()
                    })
            }),
    )
}
/// Lazily walk operation events in application order, retaining original ordinals
/// when earlier events are filtered out. Transaction-level fees are separate.
pub fn ledger_events<'a>(
    meta: &'a LedgerCloseMeta,
    filters: &'a [EventFilter],
) -> Result<impl Iterator<Item = Result<Event>> + 'a> {
    let (header, rows) = rows(meta)?;
    Ok(rows.enumerate().flat_map(move |(i, (result, meta))| {
        operation_events(
            Record {
                header,
                result,
                tx: i as u32 + 1,
            },
            meta,
            filters,
        )
    }))
}
/// Each callback finishes before the next event is decoded.
pub async fn parse_events_from_ledger_close_meta<F, Fut>(
    meta: &LedgerCloseMeta,
    filters: &[EventFilter],
    mut on_event: F,
) -> Result<()>
where
    F: FnMut(Event) -> Fut,
    Fut: Future<Output = Result<()>>,
{
    for event in ledger_events(meta, filters)? {
        on_event(event?).await?
    }
    Ok(())
}
