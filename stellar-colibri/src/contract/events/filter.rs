use super::*;

impl ContractEventDefinition {
    fn filter_error(&self, error: ColibriError) -> ColibriError {
        CEV_004.data(json!({"name":self.name()})).with_cause(error)
    }
    fn pattern(&self, mut inputs: BTreeMap<&str, Input<'_>>) -> Result<TopicFilter> {
        if self.prefix.len() + self.topics.len() > 4 {
            return Err(CEV_001.error(
                "RPC supports four constrained topics. Filter a prefix and decode locally.",
            ));
        }
        let mut segments: Vec<_> = self.prefix.iter().cloned().map(Segment::Exact).collect();
        for field in &self.topics {
            let segment = match inputs.remove(field.name.as_str()) {
                Some(input) => Segment::Exact(input.encode(&field.codec)?),
                None => Segment::Any,
            };
            segments.push(segment);
        }
        if !inputs.is_empty() {
            return Err(values::invalid("Expected only declared topic names"));
        }
        if segments.is_empty() {
            segments.push(Segment::Rest)
        }
        Ok(segments)
    }
    /// Encode named topic values using the spec, leaving omitted topics as wildcards.
    pub fn to_topic_filter(&self, values: &Value) -> Result<TopicFilter> {
        values
            .as_object()
            .ok_or_else(|| values::invalid("Expected named event topics"))
            .and_then(|obj| {
                self.pattern(
                    obj.iter()
                        .map(|(name, value)| (name.as_str(), Input::Json(value)))
                        .collect(),
                )
            })
            .map_err(|e| self.filter_error(e))
    }
    /// Check positional XDR types by topic name and construct a filter pattern.
    pub fn to_topic_filter_raw(&self, values: &[(&str, ScVal)]) -> Result<TopicFilter> {
        self.native_pattern(
            values.iter().map(|(name, v)| (*name, Input::Raw(v))),
            values.len(),
        )
    }
    /// Require matching ABI identities for schema-bound topic values.
    pub fn to_topic_filter_bound(&self, values: &[(&str, BoundValue)]) -> Result<TopicFilter> {
        self.native_pattern(
            values.iter().map(|(name, v)| (*name, Input::Bound(v))),
            values.len(),
        )
    }
    fn native_pattern<'a>(
        &self,
        values: impl Iterator<Item = (&'a str, Input<'a>)>,
        length: usize,
    ) -> Result<TopicFilter> {
        let values: BTreeMap<_, _> = values.collect();
        if values.len() != length {
            return Err(self.filter_error(values::invalid("Duplicate topic name")));
        }
        self.pattern(values).map_err(|e| self.filter_error(e))
    }
    /// Include the declaration’s contract ID restriction and encoded named topics in an
    /// RPC filter.
    pub fn to_event_filter(&self, values: &Value) -> Result<EventFilter> {
        self.to_topic_filter(values)
            .map(|pattern| self.filter(pattern))
    }
    /// Build the corresponding contract filter from named native Soroban values.
    pub fn to_event_filter_raw(&self, values: &[(&str, ScVal)]) -> Result<EventFilter> {
        self.to_topic_filter_raw(values)
            .map(|pattern| self.filter(pattern))
    }
    fn filter(&self, pattern: TopicFilter) -> EventFilter {
        EventFilter {
            event_type: Some(EventType::Contract),
            contract_ids: self.options.contract_id.iter().cloned().collect(),
            topics: vec![pattern],
        }
    }
}
enum Input<'a> {
    Json(&'a Value),
    Raw(&'a ScVal),
    Bound(&'a BoundValue),
}
impl Input<'_> {
    fn encode(self, codec: &Codec) -> Result<ScVal> {
        match self {
            Self::Json(v) => codec.encode(v),
            Self::Raw(v) => codec.validate(v).map(|()| v.clone()),
            Self::Bound(v) => codec.accept(v).cloned(),
        }
    }
}
