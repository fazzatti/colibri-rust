use super::*;
use crate::{
    values::{self, Parsed},
    wire,
};
use serde_json::Value;

/// Apparent origin of a diagnostic relative to the root contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Issuer {
    /// The emitting contract ID equals the root contract ID.
    RootInvocation,
    /// The diagnostic came from another contract in the call tree.
    SubInvocation,
}
/// Observed contract call identified by its contract and function name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionCall {
    /// Called contract.
    pub contract_id: ContractId,
    /// Function symbol supplied in the diagnostic.
    pub function_name: String,
}
/// Structured interpretation of a decoded host diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagnosticKind {
    /// A call boundary identifying the callee.
    FunctionCall(FunctionCall),
    /// A contract-specific error number.
    ContractError(u32),
    /// A diagnostic that remains available through its topics and data.
    Diagnostic,
}
/// One diagnostic event in its original simulation order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimulationDiagnostic {
    /// Zero-based position including any malformed events skipped during decoding.
    pub index: usize,
    /// Whether the host marked this event as part of a successful call.
    pub successful: bool,
    /// Emitting contract if the host identified one.
    pub contract_id: Option<ContractId>,
    /// Decoded diagnostic topics in protocol order.
    pub topics: Vec<Parsed>,
    /// Decoded event payload.
    pub data: Parsed,
    /// Recognized call or error, or a generic diagnostic.
    pub kind: DiagnosticKind,
}
/// One contract error associated with a specific emitting invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractErrorFrame {
    /// Contract-local error number.
    pub code: u32,
    /// ID of the contract reporting this error.
    pub contract_id: ContractId,
    /// Index in the original diagnostic event sequence.
    pub event_index: usize,
    /// Whether the containing call was marked successful.
    pub successful: bool,
    /// Whether the emitter matches the root contract.
    pub issued_from: Issuer,
    /// Decoded data carried by this diagnostic.
    pub data: Parsed,
}
/// Source used to determine the surfaced contract error number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ErrorSource {
    /// The last contract error frame supplied the code.
    DiagnosticEvent,
    /// The simulation error text supplied the code.
    SimulationErrorString,
}
/// Error exposed to callers and its matching diagnostic positions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurfacedError {
    /// Selected contract error number.
    pub code: u32,
    /// Evidence used to select this number.
    pub source: ErrorSource,
    /// All matching indices, allowing repeated codes in nested calls.
    pub matching_event_indexes: Vec<usize>,
}
/// Structured failure with the original RPC response and a best-effort diagnostic stack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailedSimulation {
    /// Root call when the diagnostics identify it.
    pub root_invocation: Option<FunctionCall>,
    /// Contract error selected from the response text or stack.
    pub contract_error: Option<SurfacedError>,
    /// Successfully decoded diagnostic events.
    pub diagnostic_events: Vec<SimulationDiagnostic>,
    /// Contract error frames in event order.
    pub contract_error_stack: Vec<ContractErrorFrame>,
    /// Original server error message.
    pub message: String,
    /// Original simulation response, including fields unknown to this SDK.
    pub response: Value,
}
impl std::fmt::Display for FailedSimulation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for FailedSimulation {}
impl FunctionCall {
    fn json(&self) -> Value {
        json!({"contractId":self.contract_id.to_string(),"functionName":self.function_name})
    }
}
impl SimulationDiagnostic {
    fn json(&self) -> Value {
        let mut event = json!({"index":self.index,"inSuccessfulContractCall":self.successful,"topics":self.topics.iter().map(Parsed::to_json).collect::<Vec<_>>(),"data":self.data.to_json()});
        if let Some(id) = &self.contract_id {
            event["contractId"] = id.to_string().into();
        }
        match &self.kind {
            DiagnosticKind::FunctionCall(call) => {
                event["kind"] = "function-call".into();
                event["functionCall"] = call.json();
            }
            DiagnosticKind::ContractError(code) => {
                event["kind"] = "contract-error".into();
                event["contractError"] = json!({"type":"sceContract","code":code});
            }
            DiagnosticKind::Diagnostic => event["kind"] = "diagnostic".into(),
        }
        event
    }
}
impl ContractErrorFrame {
    fn json(&self) -> Value {
        json!({"code":self.code,"contractId":self.contract_id.to_string(),"eventIndex":self.event_index,
            "inSuccessfulContractCall":self.successful,"issuedFrom":self.issued_from,"data":self.data.to_json()})
    }
}

fn call_from_topics(topics: &[Parsed]) -> Option<FunctionCall> {
    let [
        Parsed::Text(tag),
        Parsed::Bytes(raw),
        Parsed::Text(name),
        ..,
    ] = topics
    else {
        return None;
    };
    if tag != "fn_call" {
        return None;
    }
    let id = raw.as_slice().try_into().ok()?;
    Some(FunctionCall {
        contract_id: ContractId(Hash(id)),
        function_name: name.clone(),
    })
}
fn diagnostic(index: usize, raw: &DiagnosticEvent) -> SimulationDiagnostic {
    let ContractEventBody::V0(body) = &raw.event.body;
    let topics = values::parse_scvals(&body.topics);
    let kind = if let Some(call) = call_from_topics(&topics) {
        DiagnosticKind::FunctionCall(call)
    } else {
        body.topics
            .iter()
            .find_map(|topic| match topic {
                ScVal::Error(ScError::Contract(code)) => Some(DiagnosticKind::ContractError(*code)),
                _ => None,
            })
            .unwrap_or(DiagnosticKind::Diagnostic)
    };
    SimulationDiagnostic {
        index,
        successful: raw.in_successful_contract_call,
        contract_id: raw.event.contract_id.clone(),
        data: values::parse_scval(&body.data),
        topics,
        kind,
    }
}
fn error_frame(
    event: &SimulationDiagnostic,
    root: Option<&FunctionCall>,
) -> Option<ContractErrorFrame> {
    let DiagnosticKind::ContractError(code) = event.kind else {
        return None;
    };
    let contract_id = event.contract_id.clone()?;
    let issued_from = if root?.contract_id == contract_id {
        Issuer::RootInvocation
    } else {
        Issuer::SubInvocation
    };
    Some(ContractErrorFrame {
        code,
        contract_id,
        event_index: event.index,
        successful: event.successful,
        issued_from,
        data: event.data.clone(),
    })
}
/// Extract the first well-formed decimal contract error code in a host message.
pub fn contract_error_code(text: &str) -> Option<u32> {
    text.split("Error(Contract,").skip(1).find_map(|suffix| {
        let (digits, _) = suffix.trim_start().strip_prefix('#')?.split_once(')')?;
        digits
            .bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| digits.parse().ok())
            .flatten()
    })
}
fn surfaced(message: &str, stack: &[ContractErrorFrame]) -> Option<SurfacedError> {
    let (code, source) = match contract_error_code(message) {
        Some(code) => (code, ErrorSource::SimulationErrorString),
        None => (stack.last()?.code, ErrorSource::DiagnosticEvent),
    };
    let matching_event_indexes = stack
        .iter()
        .filter(|frame| frame.code == code)
        .map(|frame| frame.event_index)
        .collect();
    Some(SurfacedError {
        code,
        source,
        matching_event_indexes,
    })
}
fn failure(
    message: String,
    diagnostic_events: Vec<SimulationDiagnostic>,
    response: Value,
) -> FailedSimulation {
    let root_invocation = diagnostic_events.iter().find_map(|e| match &e.kind {
        DiagnosticKind::FunctionCall(call) => Some(call.clone()),
        _ => None,
    });
    let contract_error_stack: Vec<_> = diagnostic_events
        .iter()
        .filter_map(|e| error_frame(e, root_invocation.as_ref()))
        .collect();
    let contract_error = surfaced(&message, &contract_error_stack);
    FailedSimulation {
        message,
        response,
        diagnostic_events,
        root_invocation,
        contract_error,
        contract_error_stack,
    }
}
/// A malformed diagnostic does not hide later events. Indices refer to the
/// original response, including any skipped events.
pub fn parse_failed_simulation(response: Value) -> FailedSimulation {
    let message = response["error"].as_str().unwrap_or_default().to_owned();
    let entries = response["events"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .filter_map(|(index, encoded)| {
            let raw: DiagnosticEvent = wire::from_base64(encoded.as_str()?).ok()?;
            Some(diagnostic(index, &raw))
        })
        .collect();
    failure(message, entries, response)
}
impl FailedSimulation {
    /// Interpret already decoded diagnostics with a supplied failure message.
    pub fn from_events(message: &str, events: &[DiagnosticEvent]) -> Self {
        failure(
            message.to_owned(),
            events
                .iter()
                .enumerate()
                .map(|(i, e)| diagnostic(i, e))
                .collect(),
            json!({"error":message}),
        )
    }
    /// Borrow this typed failure when it is the immediate cause of a Colibri error.
    pub fn from_error(error: &ColibriError) -> Option<&Self> {
        use std::error::Error;
        error.source()?.downcast_ref()
    }
    /// Attach portable diagnostics and retain the full failure as the native cause.
    pub fn into_error(self) -> ColibriError {
        let mut data = json!({"simulationResponse":self.response,
            "diagnosticEvents":self.diagnostic_events.iter().map(SimulationDiagnostic::json).collect::<Vec<_>>(),
            "contractErrorStack":self.contract_error_stack.iter().map(ContractErrorFrame::json).collect::<Vec<_>>()});
        if let Some(root) = &self.root_invocation {
            data["rootInvocation"] = root.json();
        }
        let error = if let Some(err) = &self.contract_error {
            data["contractError"] = json!({"kind":"contract","code":err.code,"source":err.source,"matchingEventIndexes":err.matching_event_indexes});
            SIM_004.error(format!(
                "Transaction simulation failed with contract error #{}!",
                err.code
            ))
        } else {
            SIM_001.error("Transaction simulation failed")
        };
        error.with_data(data).with_cause(self)
    }
    /// Recover the existing SAC ID from the host's already-deployed diagnostic.
    pub fn existing_asset_contract(&self) -> Result<ContractId> {
        let Some(first) = self.diagnostic_events.first() else {
            return Err(HLP_FSR_01.failure());
        };
        let Parsed::List(items) = &first.data else {
            return Err(HLP_FSR_01.failure());
        };
        match items.as_slice() {
            [Parsed::Text(message), Parsed::Bytes(bytes), ..]
                if message == "contract already exists" =>
            {
                bytes
                    .as_slice()
                    .try_into()
                    .map(|bytes| ContractId(Hash(bytes)))
                    .map_err(|_| HLP_FSR_01.failure())
            }
            _ => Err(HLP_FSR_01.failure()),
        }
    }
}
