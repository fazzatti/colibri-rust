use super::*;
use stellar_colibri::xdr::{
    ContractEvent, ContractEventBody, ContractEventType, DiagnosticEvent, TransactionEventStage,
    TransactionMeta,
};

struct Events<'a> {
    recorder: &'a ExecutionRecorder,
    counts: EventEvidence,
    items: Vec<Value>,
}
impl Events<'_> {
    fn add(
        &mut self,
        event: &ContractEvent,
        source: &str,
        index: Option<usize>,
        stage: Option<TransactionEventStage>,
        success: Option<bool>,
    ) {
        if source == "diagnostic"
            || success == Some(false)
            || event.type_ == ContractEventType::Diagnostic
        {
            self.counts.diagnostic_count += 1;
        } else if event.type_ == ContractEventType::Contract {
            self.counts.contract_count += 1;
        } else {
            self.counts.system_count += 1;
        }
        if self.recorder.options().events == Detail::Full
            && self.items.len() < self.recorder.options().limits.entries
        {
            let ContractEventBody::V0(body) = &event.body;
            let mut item = json!({"source":source,"type":event.type_.name().to_ascii_lowercase(),"topics":body.topics,"data":body.data});
            if let Some(id) = &event.contract_id {
                item["contract"] = id.to_string().into();
            }
            if let Some(i) = index {
                item["operationIndex"] = i.into();
            }
            if let Some(stage) = stage {
                item["stage"] = super::profiling::camel(stage.name()).into();
            }
            if let Some(s) = success {
                item["successful"] = s.into();
            }
            self.items.push(item);
        }
    }
    fn diagnostics(&mut self, records: &[DiagnosticEvent]) {
        for d in records {
            // Successful diagnostics can mirror operation events, which have already been counted.
            if !d.in_successful_contract_call || d.event.type_ == ContractEventType::Diagnostic {
                self.add(
                    &d.event,
                    "diagnostic",
                    None,
                    None,
                    Some(d.in_successful_contract_call),
                );
            }
        }
    }
    fn confirmed(&mut self, meta: &TransactionMeta) -> Option<()> {
        match meta {
            TransactionMeta::V3(v) => {
                let soroban = v.soroban_meta.as_ref()?;
                for e in &soroban.events {
                    self.add(e, "operation", None, None, None);
                }
                self.diagnostics(&soroban.diagnostic_events);
            }
            TransactionMeta::V4(v) => {
                for (i, op) in v.operations.iter().enumerate() {
                    for e in &op.events {
                        self.add(e, "operation", Some(i), None, None);
                    }
                }
                for e in &v.events {
                    self.add(&e.event, "transaction", None, Some(e.stage), None);
                }
                self.diagnostics(&v.diagnostic_events);
            }
            _ => return None,
        }
        Some(())
    }
    fn finish(mut self) -> EventEvidence {
        let c = &mut self.counts;
        c.count = c.contract_count + c.system_count;
        c.omitted = c.count + c.diagnostic_count - self.items.len();
        if self.recorder.options().events == Detail::Full {
            c.items = self.recorder.safe(&Value::Array(self.items));
        }
        self.counts
    }
}
impl ExecutionRecorder {
    fn events(&self) -> Option<Events<'_>> {
        (self.options().events != Detail::None).then(|| Events {
            recorder: self,
            counts: Default::default(),
            items: vec![],
        })
    }
    /// Project confirmed transaction metadata into the configured event detail level.
    pub fn confirmed_events(&self, meta: &TransactionMeta) -> Option<EventEvidence> {
        let mut events = self.events()?;
        events.confirmed(meta)?;
        Some(events.finish())
    }
    /// Summarize or capture the host diagnostics emitted during simulation.
    pub fn simulation_events(&self, events: &[DiagnosticEvent]) -> Option<EventEvidence> {
        let mut result = self.events()?;
        for d in events {
            result.add(
                &d.event,
                "simulation",
                None,
                None,
                Some(d.in_successful_contract_call),
            );
        }
        Some(result.finish())
    }
}
