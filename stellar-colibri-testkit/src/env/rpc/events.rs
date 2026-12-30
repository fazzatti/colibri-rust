use super::*;
use pages::Cursor;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct Filter {
    #[serde(rename = "type")]
    kind: Option<String>,
    contract_ids: Vec<String>,
    topics: Vec<Vec<String>>,
}
pub(super) fn filters(p: &Value) -> EnvResult<Vec<Filter>> {
    let filters: Vec<Filter> =
        serde_json::from_value(p.get("filters").cloned().unwrap_or(json!([])))?;
    require(filters.len() <= 5, "too many event filters")?;
    for f in &filters {
        require(
            f.contract_ids.len().max(f.topics.len()) <= 5,
            "too many event patterns",
        )?;
        require(
            f.kind.as_ref().is_none_or(|s| {
                s.split(',')
                    .all(|v| matches!(v, "system" | "contract" | "diagnostic"))
            }),
            "unknown event type",
        )?;
        require(
            f.contract_ids
                .iter()
                .all(|s| s.parse::<ContractId>().is_ok()),
            "invalid contract ID",
        )?;
        for t in &f.topics {
            require(
                t.iter()
                    .all(|s| matches!(s.as_str(), "*" | "**") || decode::<ScVal>(s).is_ok()),
                "invalid topic XDR",
            )?;
            let n = t.len() - usize::from(t.last().is_some_and(|s| s == "**"));
            require(
                !t.is_empty() && n <= 4 && !t[..n].iter().any(|s| s == "**"),
                "invalid topic pattern",
            )?;
        }
    }
    Ok(filters)
}
fn topic(pattern: &[String], actual: &[String]) -> bool {
    for (i, s) in pattern.iter().enumerate() {
        if s == "**" {
            return true;
        }
        if actual.get(i).is_none_or(|v| s != "*" && s != v) {
            return false;
        }
    }
    actual.len() == pattern.len()
}
impl Filter {
    fn matches(&self, kind: &str, contract: &Option<String>, topics: &[String]) -> bool {
        self.kind
            .as_ref()
            .is_none_or(|s| s.split(',').any(|v| v == kind))
            && (self.contract_ids.is_empty()
                || contract
                    .as_ref()
                    .is_some_and(|c| self.contract_ids.contains(c)))
            && (self.topics.is_empty() || self.topics.iter().any(|t| topic(t, topics)))
    }
}
fn iso(seconds: u64) -> EnvResult<String> {
    OffsetDateTime::from_unix_timestamp(seconds.try_into().map_err(invalid)?)
        .map_err(invalid)?
        .format(&Rfc3339)
        .map_err(invalid)
}
impl Receipt {
    pub(crate) fn toid(&self, op: u32) -> u64 {
        u64::from(self.ledger) << 32 | u64::from(self.index) << 12 | u64::from(op)
    }
    pub(super) fn event_rows(&self, filters: &[Filter]) -> EnvResult<Vec<(Cursor, Value)>> {
        let meta = self.meta_v4()?;
        let mut rows = vec![];
        for fee in &meta.events {
            let (tx, op) = match fee.stage {
                TransactionEventStage::BeforeAllTxs => (0, self.index - 1),
                TransactionEventStage::AfterAllTxs => ((1 << 20) - 1, self.index - 1),
                TransactionEventStage::AfterTx => (self.index, (1 << 12) - 1),
            };
            rows.push((tx, op, 0, &fee.event))
        }
        for (i, op) in meta.operations.iter().enumerate() {
            for (j, e) in op.events.iter().enumerate() {
                rows.push((self.index, i as u32, j as u32, e))
            }
        }
        let mut result = vec![];
        for (tx, op, index, e) in rows {
            let ContractEventBody::V0(body) = &e.body;
            let topics: Vec<_> = body.topics.iter().map(b64).collect();
            let contract = e.contract_id.as_ref().map(ToString::to_string);
            let kind = match e.type_ {
                ContractEventType::Contract => "contract",
                ContractEventType::System => "system",
                ContractEventType::Diagnostic => "diagnostic",
            };
            if !filters.is_empty() && !filters.iter().any(|f| f.matches(kind, &contract, &topics)) {
                continue;
            }
            let cursor = Cursor(
                (u64::from(self.ledger) << 32) | (u64::from(tx) << 12) | u64::from(op),
                index,
            );
            let mut value = json!({"id":cursor.event_id(),"type":kind,"ledger":self.ledger,"ledgerClosedAt":iso(self.created_at)?,
                "transactionIndex":tx,"operationIndex":op,"inSuccessfulContractCall":self.is_success(),
                "txHash":hex::encode(self.hash),"contractId":contract,"topic":topics,"value":b64(&body.data)});
            self.tag_inner(&mut value);
            result.push((cursor, value))
        }
        Ok(result)
    }
}
