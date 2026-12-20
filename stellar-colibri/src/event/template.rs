use super::*;
use std::borrow::Cow;

/// An event accessor can accept more wire types than its primary filter type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaField {
    /// Name used for projection and filter arguments.
    pub name: String,
    /// First expected Soroban type or `None` for an unconstrained projection.
    pub primary: Option<ScValType>,
    /// Other accepted types for decoding.
    pub alternate_types: Vec<ScValType>,
}
impl SchemaField {
    /// Define a named field with a primary type.
    pub fn new(name: impl Into<String>, primary: ScValType) -> Self {
        Self {
            name: name.into(),
            primary: Some(primary),
            alternate_types: vec![],
        }
    }
    /// A projection with no type constraint. It cannot be used as an exact filter.
    pub fn any(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            primary: None,
            alternate_types: vec![],
        }
    }
    /// Accept another type when matching this field.
    #[must_use]
    pub fn or(mut self, alternate: ScValType) -> Self {
        self.alternate_types.push(alternate);
        self
    }
    fn matches(&self, raw: &ScVal, strict: bool) -> bool {
        let test = |t: ScValType| {
            if strict {
                wire_matches(raw, t)
            } else {
                parsed_matches(raw, t)
            }
        };
        self.primary.is_none_or(test) || self.alternate_types.iter().copied().any(test)
    }
    fn filter(&self, args: &[(&str, ScVal)]) -> Result<Segment> {
        let Some((_, val)) = args.iter().find(|(k, _)| *k == self.name) else {
            return Ok(Segment::Any);
        };
        use ScValType::*;
        if !matches!(
            self.primary,
            Some(Address | Bool | Symbol | String | U32 | I32 | Bytes)
        ) {
            return Err(
                EVT_006.data(json!({"field":self.name,"fieldType":format!("{:?}",self.primary)}))
            );
        }
        if self.primary != Some(val.discriminant()) {
            return Err(EVT_005.data(json!({"field":self.name,"actual":values::type_name(val)})));
        }
        Ok(val.clone().into())
    }
}
fn wire_matches(raw: &ScVal, kind: ScValType) -> bool {
    raw.discriminant() == kind
        && (kind != ScValType::Address
            || matches!(
                raw,
                ScVal::Address(ScAddress::Account(_) | ScAddress::Contract(_))
            ))
}
pub(crate) fn is_wide(kind: ScValType) -> bool {
    use ScValType::*;
    matches!(
        kind,
        U64 | I64 | U128 | I128 | U256 | I256 | Timepoint | Duration
    )
}
fn parsed_matches(raw: &ScVal, kind: ScValType) -> bool {
    use ScValType::*;
    match kind {
        String | Symbol | Address => matches!(values::parse_scval(raw), Parsed::Text(_)),
        I32 | U32 => matches!(raw, ScVal::I32(_) | ScVal::U32(_)),
        Map => matches!(values::parse_scval(raw), Parsed::Record(_) | Parsed::Map(_)),
        Bytes => matches!(values::parse_scval(raw), Parsed::Bytes(_)),
        t if is_wide(t) => is_wide(raw.discriminant()),
        _ => raw.discriminant() == kind,
    }
}
/// Runtime event schema with ordered topics, a leading name and a data projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventSchema {
    /// Required first topic identifying the event.
    pub name: String,
    /// Topic fields after the event name, in declaration order.
    pub topics: Vec<SchemaField>,
    /// Named projection of the event data.
    pub value: SchemaField,
    /// Allow additional trailing topics.
    pub prefix: bool,
    /// Require exact XDR discriminants for fields.
    pub wire_types: bool,
}
impl EventSchema {
    /// Start a schema with a leading event name and a single value projection.
    pub fn new(name: impl Into<String>, value: SchemaField) -> Self {
        Self {
            name: name.into(),
            value,
            topics: vec![],
            prefix: false,
            wire_types: false,
        }
    }
    /// Append a field after the previous topic.
    #[must_use]
    pub fn topic(mut self, field: SchemaField) -> Self {
        self.topics.push(field);
        self
    }
    /// Accept additional trailing topics. RPC filters end with `**`.
    #[must_use]
    pub fn prefix(mut self) -> Self {
        self.prefix = true;
        self
    }
    /// Check exact XDR arms and restrict address fields to accounts and contracts.
    #[must_use]
    pub fn strict(mut self) -> Self {
        self.wire_types = true;
        self
    }
    fn matches_name(&self, topic: &ScVal) -> bool {
        if self.wire_types && !matches!(topic, ScVal::Symbol(_)) {
            return false;
        }
        matches!(values::parse_scval(topic),Parsed::Text(text) if text==self.name)
    }
    /// Check the name, topic count, field types and data shape.
    pub fn is(&self, event: &dyn EventData) -> bool {
        let Some((name, topics)) = event.scval_topics().split_first() else {
            return false;
        };
        if topics.len() < self.topics.len() || (!self.prefix && topics.len() != self.topics.len()) {
            return false;
        }
        self.matches_name(name)
            && self
                .topics
                .iter()
                .zip(topics)
                .all(|(field, raw)| field.matches(raw, self.wire_types))
            && self.value.matches(event.scval_value(), self.wire_types)
    }
    pub(crate) fn mismatch(&self) -> ColibriError {
        EVT_005.data(json!({"schemaName":self.name,"expectedTopicCount":self.topics.len()+1}))
    }
    /// Require a matching borrowed event and expose its named fields.
    pub fn from_event<'a>(&'a self, event: &'a Event) -> Result<EventTemplate<'a>> {
        self.try_from_event(event).ok_or_else(|| self.mismatch())
    }
    /// Borrow a matching event or return `None`.
    pub fn try_from_event<'a>(&'a self, event: &'a Event) -> Option<EventTemplate<'a>> {
        self.is(event).then_some(EventTemplate {
            schema: self,
            event: Cow::Borrowed(event),
        })
    }
    /// Decode an RPC response and retain the resulting event in the projection.
    pub fn from_event_response(&self, response: EventResponse) -> Result<EventTemplate<'_>> {
        self.try_from_event_response(response)?
            .ok_or_else(|| self.mismatch())
    }
    /// Attempt to decode a matching projection from an RPC response.
    pub fn try_from_event_response(
        &self,
        response: EventResponse,
    ) -> Result<Option<EventTemplate<'_>>> {
        let event = Event::from_event_response(response)?;
        Ok(self.is(&event).then_some(EventTemplate {
            schema: self,
            event: Cow::Owned(event),
        }))
    }
    /// Encode constraints on named topics and fill unbound positions with wildcards.
    pub fn to_topic_filter(&self, args: &[(&str, ScVal)]) -> Result<TopicFilter> {
        let mut pattern = vec![Segment::Exact(values::symbol(&self.name)?)];
        for field in &self.topics {
            pattern.push(field.filter(args)?)
        }
        if self.prefix {
            pattern.push(Segment::Rest)
        }
        validate_rpc_topic_filter(&pattern)?;
        Ok(pattern)
    }
}
/// Borrows a verified event, or owns the event when decoded from a response.
#[derive(Clone, Debug)]
pub struct EventTemplate<'a> {
    schema: &'a EventSchema,
    event: Cow<'a, Event>,
}
impl std::ops::Deref for EventTemplate<'_> {
    type Target = Event;
    fn deref(&self) -> &Event {
        &self.event
    }
}
impl EventTemplate<'_> {
    /// Borrow the original topic or data value by field name.
    pub fn get_raw(&self, field: &str) -> Result<&ScVal> {
        if field == self.schema.value.name {
            return Ok(&self.event.scval_value);
        }
        self.schema
            .topics
            .iter()
            .position(|t| t.name == field)
            .map(|i| &self.event.scval_topics[i + 1])
            .ok_or_else(|| EVT_004.data(json!({"field":field})))
    }
    /// Project the named field to a dynamic value.
    pub fn get(&self, field: &str) -> Result<Parsed> {
        self.get_raw(field).map(values::parse_scval)
    }
    /// Decode the named field using its requested native representation.
    pub fn get_as<T: values::SorobanValue>(&self, field: &str) -> Result<T> {
        self.get_raw(field).and_then(T::from_scval)
    }
}
