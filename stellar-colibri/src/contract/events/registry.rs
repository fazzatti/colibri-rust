use super::*;

/// Collision-free key and original identity for a declared event.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ContractEventBinding {
    /// Original name from the contract spec.
    pub name: String,
    /// Zero-based declaration index among events with the same name.
    pub occurrence: usize,
    /// Unique lookup identifier after sanitization and collision resolution.
    pub key: String,
}

// Keep the same collision resolution as the cross-language client registry.
const RESERVED: &[&str] = &[
    "get",
    "list",
    "parse",
    "bindings",
    "contractId",
    "constructor",
    "then",
    "toJSON",
    "__proto__",
    "prototype",
    "hasOwnProperty",
    "isPrototypeOf",
    "propertyIsEnumerable",
    "toLocaleString",
    "toString",
    "valueOf",
    "__defineGetter__",
    "__defineSetter__",
    "__lookupGetter__",
    "__lookupSetter__",
];
pub(super) fn binding_key(name: &str) -> String {
    if name.is_empty() {
        return "event".into();
    }
    let mut key = String::new();
    if name.as_bytes()[0].is_ascii_digit() {
        key.push('_')
    }
    for c in name.chars() {
        key.push(if c.is_ascii_alphanumeric() || c == '$' {
            c
        } else {
            '_'
        })
    }
    key
}
/// Assign stable keys to every declaration in source order, including repeated names.
pub fn contract_event_bindings(spec: &Spec) -> Vec<ContractEventBinding> {
    let mut used: BTreeSet<_> = RESERVED.iter().copied().map(str::to_owned).collect();
    let mut counts = BTreeMap::new();
    let mut suffixes = BTreeMap::new();
    spec.events()
        .map(|event| {
            let name = event.name.to_utf8_string_lossy();
            let count = counts.entry(name.clone()).or_insert(0);
            let occurrence = *count;
            *count += 1;
            let base = binding_key(&name);
            let mut key = base.clone();
            let suffix = suffixes.entry(base.clone()).or_insert(2);
            while !used.insert(key.clone()) {
                key = format!("{base}_{suffix}");
                *suffix += 1
            }
            ContractEventBinding {
                name,
                occurrence,
                key,
            }
        })
        .collect()
}
/// Validated event declarations compiled from a single contract spec.
#[derive(Debug, Clone)]
pub struct ContractEventRegistry {
    definitions: Arc<[ContractEventDefinition]>,
    contract_id: Option<ContractId>,
}
impl ContractEventRegistry {
    /// Compile declarations and their field codecs using the chosen matching policies.
    pub fn new(spec: &Spec, options: ContractEventOptions) -> Result<Self> {
        let definitions = spec
            .events()
            .zip(contract_event_bindings(spec))
            .map(|(event, binding)| {
                ContractEventDefinition::build(spec, event, binding, options.clone())
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            definitions: definitions.into(),
            contract_id: options.contract_id,
        })
    }
    /// Extract an embedded spec from Wasm and compile its declared events.
    pub fn from_wasm(wasm: &[u8], options: ContractEventOptions) -> Result<Self> {
        Spec::from_wasm(wasm).and_then(|s| Self::new(&s, options))
    }
    /// Borrow the optional emitter restriction.
    pub fn contract_id(&self) -> Option<&ContractId> {
        self.contract_id.as_ref()
    }
    /// Inspect definitions in ABI declaration order.
    pub fn list(&self) -> &[ContractEventDefinition] {
        &self.definitions
    }
    /// Iterate the original names and generated binding keys.
    pub fn bindings(&self) -> impl Iterator<Item = &ContractEventBinding> {
        self.definitions.iter().map(|d| d.binding())
    }
    /// Find a declaration by its unique registry key.
    pub fn by_key(&self, key: &str) -> Option<&ContractEventDefinition> {
        self.definitions.iter().find(|v| v.binding.key == key)
    }
    /// Look up the first declaration with the given ABI name.
    pub fn get(&self, name: &str) -> Result<&ContractEventDefinition> {
        self.at(name, 0)
    }
    /// Look up the specified occurrence among declarations sharing an ABI name.
    pub fn at(&self, name: &str, occurrence: usize) -> Result<&ContractEventDefinition> {
        self.definitions
            .iter()
            .find(|v| v.name() == name && v.occurrence() == occurrence)
            .ok_or_else(|| CEV_002.data(json!({"name":name,"occurrence":occurrence})))
    }
    /// Never guess between two valid declarations, even when one is stricter.
    pub fn parse<'a, E: EventSource>(&self, event: &'a E) -> Result<Option<DecodedEvent<'a, E>>> {
        let mut matches = Vec::new();
        let mut decoded = None;
        for definition in self.list() {
            if let Ok(fields) = definition.decode(event) {
                matches.push(definition.name());
                decoded = Some(DecodedEvent {
                    event,
                    fields,
                    binding: definition.binding.clone(),
                })
            }
        }
        if matches.len() > 1 {
            Err(CEV_005.data(json!({"matches":matches})))
        } else {
            Ok(decoded)
        }
    }
}
