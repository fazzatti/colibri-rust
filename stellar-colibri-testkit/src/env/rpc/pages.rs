use super::*;

#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Default)]
pub(super) struct Cursor(pub u64, pub u32);
impl Cursor {
    fn parse(method: &str, s: &str) -> EnvResult<Self> {
        if method == "getEvents" {
            let (prefix, n) = s
                .split_once('-')
                .ok_or_else(|| invalid("invalid event cursor"))?;
            Ok(Self(
                prefix.parse().map_err(invalid)?,
                n.parse().map_err(invalid)?,
            ))
        } else {
            Ok(Self(s.parse().map_err(invalid)?, 0))
        }
    }
    fn ledger(self, method: &str) -> EnvResult<u32> {
        let n = if method == "getLedgers" {
            self.0
        } else {
            self.0 >> 32
        };
        n.try_into().map_err(invalid)
    }
    pub(super) fn event_id(self) -> String {
        format!("{:019}-{:010}", self.0, self.1)
    }
}
struct Page {
    start: u32,
    end: u32,
    cursor: Cursor,
    limit: usize,
    rows: Vec<Value>,
}
impl Page {
    fn new(method: &str, p: &Value, first: u32, tip: u32) -> EnvResult<Self> {
        let pagination = &p["pagination"];
        let max = if method == "getEvents" { 10000 } else { 200 };
        let limit = pagination["limit"].as_u64().unwrap_or(100);
        require((1..=max).contains(&limit), "invalid page limit")?;
        let (start, cursor) = match pagination.get("cursor") {
            Some(v) => {
                require(
                    p.get("startLedger").is_none(),
                    "choose a cursor or a start ledger",
                )?;
                let c = Cursor::parse(
                    method,
                    v.as_str()
                        .ok_or_else(|| invalid("expected a string cursor"))?,
                )?;
                (c.ledger(method)?, c)
            }
            None => {
                let n = p["startLedger"]
                    .as_u64()
                    .ok_or_else(|| invalid("missing startLedger"))?;
                (n.try_into().map_err(invalid)?, Cursor::default())
            }
        };
        let end = p["endLedger"]
            .as_u64()
            .unwrap_or(u64::MAX)
            .min(u64::from(tip) + 1) as u32;
        require(
            start >= first && start < end,
            "invalid or expired ledger range",
        )?;
        Ok(Self {
            start,
            end,
            cursor,
            limit: limit as usize,
            rows: vec![],
        })
    }
    fn push(&mut self, cursor: Cursor, row: Value) {
        if cursor > self.cursor && self.rows.len() < self.limit {
            self.rows.push(row);
            self.cursor = cursor;
        }
    }
    fn add(
        &mut self,
        method: &str,
        b: &ledger::Block,
        filters: &[events::Filter],
    ) -> EnvResult<()> {
        let ledger = u64::from(b.header.header.ledger_seq);
        match method {
            "getLedgers" => self.push(Cursor(ledger, 0), b.json()),
            "getTransactions" => {
                self.cursor = self.cursor.max(Cursor((ledger << 32) | 1, 0));
                for r in &b.receipts {
                    self.push(Cursor(r.toid(1), 0), r.json()?);
                }
            }
            _ => {
                let mut events = vec![];
                for r in &b.receipts {
                    events.extend(r.event_rows(filters)?);
                }
                events.sort_by_key(|row| row.0);
                for (id, row) in events {
                    self.push(id, row);
                }
            }
        }
        Ok(())
    }
    fn token(&self, method: &str) -> String {
        if method != "getEvents" {
            return self.cursor.0.to_string();
        }
        if self.rows.len() == self.limit {
            self.cursor.event_id()
        } else {
            Cursor((u64::from(self.end) << 32) - 1, u32::MAX).event_id()
        }
    }
}
impl State {
    pub(super) fn page(&self, method: &str, p: &Value) -> EnvResult<Value> {
        let first = self
            .chain
            .front()
            .expect("genesis")
            .header
            .header
            .ledger_seq;
        let mut page = Page::new(method, p, first, self.book.seq())?;
        let filters = events::filters(p)?;
        let name = match method {
            "getLedgers" => "ledgers",
            "getTransactions" => "transactions",
            _ => "events",
        };
        for block in self.chain.iter().skip((page.start - first) as usize) {
            if block.header.header.ledger_seq >= page.end || page.rows.len() == page.limit {
                break;
            }
            page.add(method, block, &filters)?;
        }
        let mut v = self.bounds(json!({"cursor":page.token(method)}));
        v[name] = page.rows.into();
        Ok(v)
    }
}
