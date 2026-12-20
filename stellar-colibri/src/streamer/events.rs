use super::*;
use crate::{
    event::{EventId, EventResponse, ledger_events},
    ledger_parser::decode_metadata_base64,
    wire,
};
use ingest::successor;
use ledgers::{ArchivePage, Completion, fetch};
use std::collections::HashSet;

struct Events {
    filters: Vec<EventFilter>,
    raw: Vec<Value>,
}
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page {
    #[serde(default, deserialize_with = "crate::rpc::nullable_vec")]
    events: Vec<EventResponse>,
    cursor: Option<String>,
    latest_ledger: u32,
}
impl Events {
    fn request(&self, seq: u32, next: u32, limit: u32, cursor: Option<&str>) -> Value {
        match cursor {
            Some(c) => json!({"filters":self.raw,"pagination":{"limit":limit,"cursor":c}}),
            None => {
                json!({"filters":self.raw,"startLedger":seq,"endLedger":next,"pagination":{"limit":limit}})
            }
        }
    }
}
async fn deliver(
    ctx: &mut IngestContext<'_, Event>,
    page: Vec<EventResponse>,
    seen: &mut HashSet<EventId>,
    seq: u32,
) -> Result<bool> {
    for response in page {
        if !ctx.is_running() {
            break;
        }
        let event = Event::from_event_response(response)?;
        if event.ledger > seq {
            return Ok(true);
        }
        if event.ledger == seq && seen.insert(event.id) {
            ctx.emit(event).await?
        }
    }
    Ok(false)
}
#[async_trait]
impl LiveIngestor<Event> for Events {
    async fn ingest_live(
        &self,
        ctx: &mut IngestContext<'_, Event>,
        seq: u32,
        _stop: Option<u32>,
    ) -> Result<LiveIngestion> {
        let next = successor(seq)?;
        let mut seen = HashSet::new();
        let mut cursors = HashSet::new();
        let mut cursor = None::<String>;
        while ctx.is_running() {
            let request = self.request(seq, next, ctx.settings.limit, cursor.as_deref());
            let page: Page = ctx.rpc.call("getEvents", request).await?;
            let empty = page.events.is_empty();
            if deliver(ctx, page.events, &mut seen, seq).await? {
                return Ok(LiveIngestion::resume(next, false));
            }
            if !ctx.is_running() {
                break;
            }
            let Some(token) = page.cursor.filter(|s| !empty && !s.is_empty()) else {
                return Ok(drained(seq, next, page.latest_ledger));
            };
            if !cursors.insert(token.clone()) {
                return Err(RPC_004.error("Non-advancing getEvents cursor"));
            }
            cursor = Some(token);
            ctx.wait(ctx.settings.paging_interval).await;
        }
        Ok(LiveIngestion::resume(seq, false))
    }
}
fn drained(seq: u32, next: u32, tip: u32) -> LiveIngestion {
    let resume = if tip < seq { seq } else { next };
    LiveIngestion::resume(resume, tip <= seq)
}

#[async_trait]
impl ArchivePage<Event> for Events {
    async fn read(
        &self,
        ctx: &mut IngestContext<'_, Event>,
        seq: u32,
        _stop: u32,
    ) -> Result<Completion> {
        let page = fetch(ctx.rpc, seq).await?;
        for entry in page.ledgers {
            if !ctx.is_running() {
                return Ok(Completion::Partial);
            }
            let xdr = entry["metadataXdr"]
                .as_str()
                .ok_or_else(|| RPC_006.failure())?;
            let meta = decode_metadata_base64(xdr, wire::MAX_XDR_BYTES)?;
            for item in ledger_events(&meta, &self.filters)? {
                if !ctx.is_running() {
                    return Ok(Completion::Partial);
                }
                ctx.emit(item?).await?
            }
        }
        if ctx.is_running() {
            Ok(Completion::Complete(seq))
        } else {
            Ok(Completion::Partial)
        }
    }
}
impl RpcStreamer<Event> {
    /// Stream matching contract and system events through live RPC or archive ledger
    /// metadata.
    pub fn event(config: impl Into<StreamConfig>, filters: Vec<EventFilter>) -> Result<Self> {
        let raw = filters
            .iter()
            .map(EventFilter::to_raw_event_filter)
            .collect::<Result<_>>()?;
        Self::new(config).map(|s| s.builtin(Events { filters, raw }))
    }
}
