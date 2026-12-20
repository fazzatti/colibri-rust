use super::*;

/// RPC topic patterns allow up to four constraints and one optional trailing `Rest`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment {
    /// Require a topic equal to this Soroban value.
    Exact(ScVal),
    /// Matches one value (`*`).
    Any,
    /// Matches zero or more values (`**`).
    Rest,
}
impl From<ScVal> for Segment {
    fn from(v: ScVal) -> Self {
        Self::Exact(v)
    }
}
impl Segment {
    fn encode(&self) -> Result<String> {
        match self {
            Self::Any => Ok("*".into()),
            Self::Rest => Ok("**".into()),
            Self::Exact(v) => wire::base64(v),
        }
    }
    /// Preserve both segment descriptions even when XDR conversion fails.
    pub fn comparison_error(
        &self,
        actual: &ScVal,
        cause: impl std::error::Error + Send + Sync + 'static,
    ) -> ColibriError {
        let expected = wire::soft_xdr(|| self.encode());
        let received = wire::soft_xdr(|| wire::base64(actual));
        EVF_002
            .caused_by(cause)
            .with_details(format!(
                "Could not compare filter segment {expected} with event segment {received}"
            ))
            .with_data(json!({"filterSegment":expected,"eventSegment":received}))
    }
    fn matches(&self, actual: &ScVal) -> Result<bool> {
        match self {
            Self::Any | Self::Rest => Ok(true),
            Self::Exact(v) => wire::encode(v)
                .and_then(|bytes| wire::encode(actual).map(|other| bytes == other))
                .map_err(|e| self.comparison_error(actual, e)),
        }
    }
}
/// Ordered topic constraints with an optional final rest wildcard.
pub type TopicFilter = Vec<Segment>;
fn invalid(length: usize) -> ColibriError {
    EVF_003.data(json!({"length":length})).with_details("Use up to four constrained segments and an optional trailing **, with at most five patterns or contract IDs.")
}
/// Validate one to four topic constraints or a pattern ending with a single `**`
/// wildcard.
pub fn validate_rpc_topic_filter(pattern: &[Segment]) -> Result<()> {
    let constrained = pattern.strip_suffix(&[Segment::Rest]).unwrap_or(pattern);
    if pattern.is_empty() || constrained.len() > 4 || constrained.contains(&Segment::Rest) {
        return Err(invalid(pattern.len()));
    }
    Ok(())
}
fn encode(pattern: &TopicFilter) -> Result<Vec<String>> {
    validate_rpc_topic_filter(pattern)?;
    pattern.iter().map(Segment::encode).collect()
}
/// Match a validated pattern locally against raw topics, including single and rest
/// wildcards.
pub fn topics_match(pattern: &[Segment], topics: &[ScVal]) -> Result<bool> {
    validate_rpc_topic_filter(pattern)?;
    let required = pattern.strip_suffix(&[Segment::Rest]).unwrap_or(pattern);
    if topics.is_empty() && !required.is_empty() {
        return Err(EVF_001
            .error("Event has no topics")
            .with_details(
                "The event does not contain any topics, but the filter requires topics to match.",
            )
            .with_data(json!({})));
    }
    for (segment, actual) in required.iter().zip(topics) {
        if !segment.matches(actual)? {
            return Ok(false);
        }
    }
    Ok(topics.len() == required.len()
        || (pattern.len() != required.len() && topics.len() > required.len()))
}

/// RPC and local filter. Distinct criteria are combined and alternatives within each list
/// are allowed.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct EventFilter {
    /// Optional restriction to system or contract events.
    pub event_type: Option<EventType>,
    /// Accepted emitters, empty to accept any.
    pub contract_ids: Vec<ContractId>,
    /// Alternative topic patterns, empty for no topic restriction.
    pub topics: Vec<TopicFilter>,
}
impl EventFilter {
    /// Create an unrestricted event filter.
    pub fn new() -> Self {
        Self::default()
    }
    /// Limit the filter to one event kind.
    #[must_use]
    pub fn of_type(mut self, kind: EventType) -> Self {
        self.event_type = Some(kind);
        self
    }
    /// Add an accepted emitter.
    #[must_use]
    pub fn contract(mut self, id: ContractId) -> Self {
        self.contract_ids.push(id);
        self
    }
    /// Append an alternative topic pattern.
    #[must_use]
    pub fn topic(mut self, pattern: TopicFilter) -> Self {
        self.topics.push(pattern);
        self
    }
    /// Check RPC limits and encode the filter as request JSON with base64 XDR topics.
    pub fn to_raw_event_filter(&self) -> Result<Value> {
        let size = self.contract_ids.len().max(self.topics.len());
        if size > 5 {
            return Err(invalid(size));
        }
        let mut out = json!({});
        if let Some(t) = self.event_type {
            out["type"] = json!(t)
        }
        if !self.contract_ids.is_empty() {
            out["contractIds"] = json!(
                self.contract_ids
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
            )
        }
        if !self.topics.is_empty() {
            out["topics"] = json!(self.topics.iter().map(encode).collect::<Result<Vec<_>>>()?)
        }
        Ok(out)
    }
    /// Test the optional event kind restriction.
    pub fn matches_type(&self, kind: EventType) -> bool {
        self.event_type.is_none_or(|t| t == kind)
    }
    /// Check whether the specified contract is accepted.
    pub fn matches_contract_id(&self, id: &ContractId) -> bool {
        self.contract_ids.is_empty() || self.contract_ids.contains(id)
    }
    /// Accept a matching pattern or an unrestricted topic list.
    pub fn matches_topics(&self, topics: &[ScVal]) -> Result<bool> {
        for pattern in &self.topics {
            if topics_match(pattern, topics)? {
                return Ok(true);
            }
        }
        Ok(self.topics.is_empty())
    }
}
/// Within one filter all specified conditions must hold. Filters are alternatives.
/// As in the TypeScript ledger parser, unavailable fields skip their condition.
pub fn is_included_in_filters(
    filters: &[EventFilter],
    kind: Option<EventType>,
    id: Option<&ContractId>,
    topics: Option<&[ScVal]>,
) -> Result<bool> {
    for filter in filters {
        if kind.is_some_and(|t| !filter.matches_type(t)) {
            continue;
        }
        if id.is_some_and(|id| !filter.matches_contract_id(id)) {
            continue;
        }
        if let Some(topics) = topics
            && !filter.matches_topics(topics)?
        {
            continue;
        }
        return Ok(true);
    }
    Ok(filters.is_empty())
}
