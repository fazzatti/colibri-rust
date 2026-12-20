use super::*;

#[derive(Debug, Clone)]
pub(super) struct Field {
    pub name: String,
    pub codec: Codec,
}
/// Compiled declaration with prefix, topic and data validation for one event.
#[derive(Debug, Clone)]
pub struct ContractEventDefinition {
    pub(super) binding: ContractEventBinding,
    pub(super) options: ContractEventOptions,
    pub(super) prefix: Vec<ScVal>,
    pub(super) topics: Vec<Field>,
    data: Vec<Field>,
    format: ScSpecEventDataFormat,
}
impl ContractEventDefinition {
    /// Compile a standalone declaration using the enclosing spec’s type definitions.
    pub fn new(
        spec: &Spec,
        declaration: &ScSpecEventV0,
        options: ContractEventOptions,
    ) -> Result<Self> {
        let name = declaration.name.to_utf8_string_lossy();
        Self::build(
            spec,
            declaration,
            ContractEventBinding {
                name: name.clone(),
                occurrence: 0,
                key: binding_key(&name),
            },
            options,
        )
    }
    pub(super) fn build(
        spec: &Spec,
        declaration: &ScSpecEventV0,
        binding: ContractEventBinding,
        options: ContractEventOptions,
    ) -> Result<Self> {
        let mut names = BTreeSet::new();
        let mut topics = Vec::new();
        let mut data = Vec::new();
        for param in declaration.params.iter() {
            let name = param.name.to_utf8_string_lossy();
            if !names.insert(name.clone()) {
                return Err(CEV_001.error(format!("Duplicate event parameter {name}")));
            }
            let codec = spec
                .codec(&param.type_)
                .map_err(|e| CEV_001.caused_by(e))?
                .with_struct_fields(options.struct_fields);
            let field = Field { name, codec };
            match param.location {
                ScSpecEventParamLocationV0::Data => data.push(field),
                ScSpecEventParamLocationV0::TopicList => topics.push(field),
            }
        }
        let format = declaration.data_format;
        if format == ScSpecEventDataFormat::SingleValue && data.len() != 1 {
            return Err(CEV_001.error("A single-value event needs one data field"));
        }
        let prefix = declaration
            .prefix_topics
            .iter()
            .cloned()
            .map(ScVal::Symbol)
            .collect();
        Ok(Self {
            binding,
            options,
            prefix,
            topics,
            data,
            format,
        })
    }
    /// Original ABI declaration name.
    pub fn name(&self) -> &str {
        &self.binding.name
    }
    /// Zero-based occurrence of this name in the registry.
    pub fn occurrence(&self) -> usize {
        self.binding.occurrence
    }
    /// Original name and unique registry key for this declaration.
    pub fn binding(&self) -> &ContractEventBinding {
        &self.binding
    }
    /// Check the emitter, topics and data against the complete declaration.
    pub fn is(&self, event: &dyn EventSource) -> bool {
        self.decode(event).is_ok()
    }
    fn decoded<'a, E>(&self, event: &'a E, fields: Fields) -> DecodedEvent<'a, E> {
        DecodedEvent {
            event,
            fields,
            binding: self.binding.clone(),
        }
    }
    /// Require an event that matches this declaration and return its decoded fields.
    pub fn from_event<'a, E: EventSource>(&self, event: &'a E) -> Result<DecodedEvent<'a, E>> {
        self.decode(event).map(|fields| self.decoded(event, fields))
    }
    /// Return `None` on a declaration mismatch and propagate other failures.
    pub fn try_from_event<'a, E: EventSource>(
        &self,
        event: &'a E,
    ) -> Result<Option<DecodedEvent<'a, E>>> {
        self.try_decode(event)
            .map(|result| result.map(|fields| self.decoded(event, fields)))
    }

    fn decode_topics<'a>(
        &self,
        event: &'a dyn EventSource,
        fields: &mut dyn FieldSink<'a>,
    ) -> Result<()> {
        if !event.is_contract_event()
            || self
                .options
                .contract_id
                .as_ref()
                .is_some_and(|id| event.contract_id() != Some(id))
        {
            return Err(values::invalid("Event type or contract does not match"));
        }
        let topics = event
            .scval_topics()
            .strip_prefix(self.prefix.as_slice())
            .ok_or_else(|| values::invalid("Unexpected event prefix"))?;
        if topics.len() != self.topics.len() {
            return Err(values::invalid("Unexpected topic count"));
        }
        decode_fields(&self.topics, topics, fields)
    }
    fn decode_data<'a>(&self, value: &'a ScVal, fields: &mut dyn FieldSink<'a>) -> Result<()> {
        match self.format {
            ScSpecEventDataFormat::SingleValue => {
                decode_fields(&self.data, std::slice::from_ref(value), fields)
            }
            ScSpecEventDataFormat::Vec => decode_fields(
                &self.data,
                values::exact_vector(value, self.data.len())?,
                fields,
            ),
            ScSpecEventDataFormat::Map => self.decode_map(value, fields),
        }
    }
    fn decode_map<'a>(&self, value: &'a ScVal, fields: &mut dyn FieldSink<'a>) -> Result<()> {
        let mut map = BTreeMap::new();
        for entry in values::map_ref(value)? {
            map.insert(Symbol::from_scval(&entry.key)?.to_string(), &entry.val);
        }
        if self.options.data_fields == StructFields::Strict
            && (map.len() != self.data.len()
                || self.data.iter().any(|f| !map.contains_key(&f.name)))
        {
            return Err(values::invalid("Event fields differ from specification"));
        }
        for f in &self.data {
            let raw = map.get(&f.name).copied().unwrap_or(&ScVal::Void);
            fields.write(f, raw)?;
        }
        Ok(())
    }
}
fn decode_fields<'a>(
    declarations: &[Field],
    values: &'a [ScVal],
    fields: &mut dyn FieldSink<'a>,
) -> Result<()> {
    for (field, raw) in declarations.iter().zip(values) {
        fields.write(field, raw)?;
    }
    Ok(())
}
trait FieldSink<'a> {
    fn write(&mut self, field: &Field, raw: &'a ScVal) -> Result<()>;
}
impl FieldSink<'_> for Fields {
    fn write(&mut self, field: &Field, raw: &ScVal) -> Result<()> {
        field.codec.decode(raw).map(|value| {
            self.insert(field.name.clone(), value);
        })
    }
}
/// Validated, borrowed fields for native generated event types. This preserves
/// integer widths, symbol/string tags, and arbitrary `ScVal` data.
#[derive(Debug, Default)]
pub struct NativeEventFields<'a>(BTreeMap<String, &'a ScVal>);
impl NativeEventFields<'_> {
    /// Decode a validated native field as the requested Rust type.
    pub fn get<T: SorobanValue>(&self, name: &str) -> Result<T> {
        let value = self
            .0
            .get(name)
            .ok_or_else(|| CEV_003.error(format!("Unknown event field {name}")))?;
        T::from_scval(value)
    }
}
impl<'a> FieldSink<'a> for NativeEventFields<'a> {
    fn write(&mut self, field: &Field, raw: &'a ScVal) -> Result<()> {
        field.codec.validate(raw).map(|()| {
            self.0.insert(field.name.clone(), raw);
        })
    }
}
/// Associate a generated event type with its exact declaration.
pub trait DeclaredEvent: Sized {
    /// Original event symbol.
    const NAME: &'static str;
    /// Zero-based occurrence within declarations of this name.
    const OCCURRENCE: usize = 0;
    /// Construct the native event from borrowed, validated Soroban fields.
    fn from_fields(fields: &NativeEventFields<'_>) -> Result<Self>;
}
impl ContractEventDefinition {
    fn decode_into<'a>(
        &self,
        event: &'a dyn EventSource,
        fields: &mut dyn FieldSink<'a>,
    ) -> Result<()> {
        self.decode_topics(event, fields)
            .and_then(|()| self.decode_data(event.scval_value(), fields))
            .map_err(|e| CEV_003.data(json!({"name":self.name()})).with_cause(e))
    }
    /// Validate the input and borrow the exact protocol values without an intermediate
    /// JSON representation.
    pub fn native_fields<'a>(&self, event: &'a dyn EventSource) -> Result<NativeEventFields<'a>> {
        let mut fields = NativeEventFields::default();
        self.decode_into(event, &mut fields).map(|()| fields)
    }
}
impl ContractEventRegistry {
    /// Decode a matching event directly into a generated type.
    pub fn decode_as<T: DeclaredEvent>(&self, event: &dyn EventSource) -> Result<T> {
        self.at(T::NAME, T::OCCURRENCE)
            .and_then(|def| def.native_fields(event))
            .and_then(|f| T::from_fields(&f))
    }
    /// Decode the generated type only when its declaration matches.
    pub fn try_decode_as<T: DeclaredEvent>(&self, event: &dyn EventSource) -> Result<Option<T>> {
        optional(self.decode_as(event))
    }
}
impl EventDecoder for ContractEventDefinition {
    fn decode(&self, event: &dyn EventSource) -> Result<Fields> {
        let mut fields = Fields::new();
        self.decode_into(event, &mut fields).map(|()| fields)
    }
}
