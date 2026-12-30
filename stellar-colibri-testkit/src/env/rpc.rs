use super::*;
mod events;
mod pages;

fn parse<T: ReadXdr>(v: &Value) -> EnvResult<T> {
    decode(v.as_str().ok_or_else(|| invalid("expected base64 XDR"))?)
}
fn row(b: &Book, key: LedgerKey) -> Option<Value> {
    let e = b.live(&key)?;
    let mut v = json!({"key":b64(&key),"xdr":b64(&e.data),"extXdr":b64(&e.ext),"lastModifiedLedgerSeq":e.last_modified_ledger_seq});
    if let Some(end) = b.ttl(&key) {
        v["liveUntilLedgerSeq"] = end.into();
    }
    Some(v)
}
impl State {
    fn entries(&self, p: &Value) -> EnvResult<Value> {
        let keys = p["keys"]
            .as_array()
            .ok_or_else(|| invalid("keys must be an array"))?;
        require((1..=200).contains(&keys.len()), "expected 1 to 200 keys")?;
        let mut found = vec![];
        for key in keys {
            if let Some(v) = row(&self.book, parse(key)?) {
                found.push(v);
            }
        }
        Ok(json!({"entries":found,"latestLedger":self.book.seq()}))
    }
    fn tip(&self) -> &LedgerHeader {
        &self.chain.back().expect("closed ledger").header.header
    }
    fn bounds(&self, mut value: Value) -> Value {
        let first = &self.chain.front().expect("genesis").header.header;
        value["latestLedger"] = self.book.seq().into();
        value["latestLedgerCloseTime"] = self.tip().scp_value.close_time.0.to_string().into();
        value["oldestLedger"] = first.ledger_seq.into();
        value["oldestLedgerCloseTime"] = first.scp_value.close_time.0.to_string().into();
        value
    }
    fn fees(&self, smart: bool) -> Value {
        let mut amounts = vec![];
        let window = if smart { 50 } else { 10 };
        let len = self.chain.len().min(window);
        for r in self.chain.iter().rev().take(len).flat_map(|b| &b.receipts) {
            let tx = tx::inner(&r.envelope).tx;
            if matches!(tx.ext, TransactionExt::V1(_)) == smart {
                let n = tx.operations.len()
                    + usize::from(matches!(r.envelope, TransactionEnvelope::TxFeeBump(_)));
                amounts.push(r.inclusion_fee() / n.max(1) as i64);
            }
        }
        amounts.sort_unstable();
        let count = amounts.len();
        let mut v =
            json!({"transactionCount":count.to_string(),"ledgerCount":if count==0{0}else{len}});
        for (name, pct) in [
            ("min", 0),
            ("p10", 10),
            ("p20", 20),
            ("p30", 30),
            ("p40", 40),
            ("p50", 50),
            ("p60", 60),
            ("p70", 70),
            ("p80", 80),
            ("p90", 90),
            ("p95", 95),
            ("p99", 99),
            ("max", 100),
        ] {
            let value = amounts
                .get(count.saturating_sub(1) * pct / 100)
                .copied()
                .unwrap_or(0);
            v[name] = value.to_string().into();
        }
        let mode = amounts
            .chunk_by(|a, b| a == b)
            .max_by_key(|g| g.len())
            .map_or(0, |g| g[0]);
        v["mode"] = mode.to_string().into();
        v
    }
    fn read(&self, method: &str, p: &Value) -> EnvResult<Value> {
        let h = self.tip();
        match method {
            "getHealth" => {
                Ok(self
                    .bounds(json!({"status":"healthy","ledgerRetentionWindow":self.cfg.history})))
            }
            "getNetwork" => {
                Ok(json!({"passphrase":self.cfg.passphrase,"protocolVersion":h.ledger_version}))
            }
            "getVersionInfo" => Ok(
                json!({"version":env!("CARGO_PKG_VERSION"),"protocolVersion":30,"captiveCoreVersion":"stellar-colibri-testkit/env","commitHash":"","buildTimestamp":""}),
            ),
            "getLatestLedger" => Ok(
                json!({"id":hex::encode(hash(h).0),"sequence":h.ledger_seq,"protocolVersion":h.ledger_version,
                "closeTime":self.tip().scp_value.close_time.0.to_string(),"headerXdr":b64(h),"metadataXdr":self.chain.back().expect("tip").json()["metadataXdr"]}),
            ),
            "getFeeStats" => Ok(
                json!({"inclusionFee":self.fees(false),"sorobanInclusionFee":self.fees(true),"latestLedger":h.ledger_seq}),
            ),
            "getLedgerEntries" => self.entries(p),
            "getTransaction" => self.lookup(p),
            "getTransactions" | "getLedgers" | "getEvents" => self.page(method, p),
            "simulateTransaction" => self.simulate(&parse(&p["transaction"])?, p),
            _ => Err(invalid("method not found")),
        }
    }
    pub(crate) fn lookup(&self, p: &Value) -> EnvResult<Value> {
        let s = p["hash"].as_str().ok_or_else(|| invalid("missing hash"))?;
        let mut h = [0; 32];
        hex::decode_to_slice(s, &mut h).map_err(invalid)?;
        let v = match self.receipt(&h) {
            Some(r) => r.json()?,
            None => {
                json!({"status":"NOT_FOUND","txHash":s,"applicationOrder":0,"feeBump":false,"events":{},"ledger":0,"createdAt":"0"})
            }
        };
        Ok(self.bounds(v))
    }
    fn dispatch(&mut self, method: &str, p: &Value) -> EnvResult<Value> {
        require(p.is_object() || p.is_null(), "expected named parameters")?;
        if method == "sendTransaction" {
            let mut ack = self.submit(parse(&p["transaction"])?)?.json();
            ack["latestLedger"] = self.book.seq().into();
            ack["latestLedgerCloseTime"] = self.tip().scp_value.close_time.0.to_string().into();
            Ok(ack)
        } else {
            self.read(method, p)
        }
    }
}
impl Receipt {
    pub(crate) fn inclusion_fee(&self) -> i64 {
        let fees = self
            .meta_v4()
            .ok()
            .and_then(|m| m.soroban_meta.as_ref())
            .map(|m| &m.ext);
        let resources = match fees {
            Some(SorobanTransactionMetaExt::V1(f)) => f
                .total_non_refundable_resource_fee_charged
                .saturating_add(f.total_refundable_resource_fee_charged),
            _ => 0,
        };
        self.result.fee_charged.saturating_sub(resources)
    }
}
impl StellarEnv {
    /// Call a named Stellar RPC method with JSON parameters. Returns its result without an envelope.
    /// Pass named parameters including base64 XDR where required. The returned value is
    /// the method result, including any simulation error or transaction status.
    /// Use [Self::json_rpc] for a JSON-RPC envelope with an ID and protocol error code.
    /// A lost response returns an I/O error after the normal state transition.
    ///
    /// ```rust
    /// use serde_json::json;
    /// use stellar_colibri_testkit::env::{RpcFault, StellarEnv};
    /// let env = StellarEnv::new();
    /// env.fail_next(RpcFault::Unavailable);
    /// assert!(env.rpc("getHealth", json!({})).is_err());
    /// assert_eq!(env.rpc("getHealth", json!({}))?["latestLedger"], 1);
    /// # Ok::<(), stellar_colibri_testkit::env::EnvError>(())
    /// ```
    pub fn rpc(&self, method: &str, params: Value) -> EnvResult<Value> {
        let mut s = self.state();
        let fault = s.fault.take();
        if fault == Some(RpcFault::Unavailable) {
            return Err(std::io::Error::other("RPC unavailable").into());
        }
        let result = s.dispatch(method, &params)?;
        if fault == Some(RpcFault::LostResponse) {
            return Err(std::io::Error::other("RPC response lost").into());
        }
        Ok(result)
    }
    /// Process a single JSON-RPC 2.0 request. Protocol errors are encoded in the response.
    /// An injected transport fault propagates separately.
    pub fn json_rpc(&self, request: Value) -> EnvResult<Value> {
        let id = &request["id"];
        let error = |code: i32, message: String| json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}});
        if request["jsonrpc"] != "2.0" || !request["method"].is_string() {
            return Ok(error(-32600, "invalid request".into()));
        }
        match self.rpc(
            request["method"].as_str().expect("method"),
            request["params"].clone(),
        ) {
            Ok(v) => Ok(json!({"jsonrpc":"2.0","id":id,"result":v})),
            Err(e @ EnvError::Io(_)) => Err(e),
            Err(e) => {
                let code = if matches!(&e,EnvError::Invalid(s) if s=="method not found") {
                    -32601
                } else {
                    -32602
                };
                Ok(error(code, e.to_string()))
            }
        }
    }
}
