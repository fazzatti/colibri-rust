//! Structured events, bounded diagnostics and atomic evidence exports.
use super::*;
use async_trait::async_trait;
use std::{
    path::Path,
    sync::{Arc, Mutex},
};
mod error;
mod writer;
pub use error::*;
pub use writer::*;

/// Receive progress independently of the retained report.
#[async_trait]
pub trait VerificationLogger: Send + Sync {
    /// Process a single structured event.
    async fn log(&self, event: &VerificationLogEvent) -> Result<()>;
}
/// Optional progress sink with configurable handling of sink errors.
#[derive(Clone, Default)]
pub struct VerificationLogging {
    /// Custom recipient of verification events.
    pub logger: Option<Arc<dyn VerificationLogger>>,
    /// Propagate logger failures to the verification pipeline.
    pub strict: bool,
}
/// In-memory sink that keeps the first events up to a fixed capacity.
#[derive(Clone)]
pub struct BoundedVerificationLogCollector {
    maximum: usize,
    events: Arc<Mutex<Vec<VerificationLogEvent>>>,
}
impl Default for BoundedVerificationLogCollector {
    fn default() -> Self {
        Self::new(256)
    }
}
impl BoundedVerificationLogCollector {
    /// Set the event capacity, with a minimum of one.
    pub fn new(maximum: usize) -> Self {
        Self {
            maximum: maximum.max(1),
            events: Default::default(),
        }
    }
    /// Clone the events retained so far in arrival order.
    pub fn events(&self) -> Vec<VerificationLogEvent> {
        self.events.lock().unwrap().clone()
    }
}
#[async_trait]
impl VerificationLogger for BoundedVerificationLogCollector {
    async fn log(&self, event: &VerificationLogEvent) -> Result<()> {
        let mut values = self.events.lock().unwrap();
        if values.len() < self.maximum {
            values.push(event.clone())
        }
        Ok(())
    }
}
fn bound(mut event: VerificationLogEvent, maximum: usize) -> VerificationLogEvent {
    if serde_json::to_vec(&event).expect("structured log").len() > maximum {
        event.message = event.message.chars().take(maximum / 4).collect();
        event.message.push_str("[event truncated by Colibri]");
        event.data = None;
    }
    event
}
impl VerificationLogging {
    /// Forward an already bounded event, then append it or one stable marker.
    pub async fn record(
        &self,
        logs: &mut Vec<VerificationLogEvent>,
        event: VerificationLogEvent,
        limits: &BuildVerificationLimits,
    ) -> Result<()> {
        let event = bound(event, limits.max_log_bytes);
        if let Some(sink) = &self.logger
            && let Err(e) = sink.log(&event).await
            && self.strict
        {
            return Err(BLDV_074.caused_by(e));
        }
        if limits.max_log_events == 0 {
            return Ok(());
        }
        if logs.len() >= limits.max_log_events {
            logs.truncate(limits.max_log_events - 1);
            logs.push(VerificationLogEvent {
                timestamp: event.timestamp,
                stage: event.stage,
                level: Level::Warning,
                code: "BLDV_LOG_TRUNCATED".into(),
                message: "Additional structured verification events were omitted.".into(),
                data: None,
            });
        } else {
            logs.push(event);
        }
        Ok(())
    }
}
/// New event, preceding events and policies for a single append.
pub struct RecordVerificationLogInput<'a> {
    /// Event to forward and record.
    pub event: VerificationLogEvent,
    /// Current log entries, left unchanged.
    pub logs: &'a [VerificationLogEvent],
    /// Event and message budgets.
    pub limits: &'a BuildVerificationLimits,
    /// Sink and error propagation policy.
    pub logging: &'a VerificationLogging,
}
/// Notify the sink and return an updated, bounded copy of the log.
pub async fn record_verification_log(
    input: RecordVerificationLogInput<'_>,
) -> Result<Vec<VerificationLogEvent>> {
    let mut values = input.logs.to_vec();
    input
        .logging
        .record(&mut values, input.event, input.limits)
        .await
        .map(|()| values)
}
