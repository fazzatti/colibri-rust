use super::*;
use stellar_colibri::contract::events::contract_event_bindings;

fn topics(fields: &[Field], e: &ScSpecEventV0, topics_name: &str, wire: &str, n: usize) -> String {
    let mut members = String::new();
    let mut encode = String::new();
    for (f, param) in fields.iter().zip(&e.params) {
        if param.location == ScSpecEventParamLocationV0::TopicList {
            members.push_str(&format!("{}pub {}:Option<{}>,", f.doc, f.name, f.ty));
            encode.push_str(&format!(
                "if let Some(v)=&self.{}{{values.push(({:?},sdk::SorobanValue::to_scval(v)?));}}",
                f.name, f.abi
            ));
        }
    }
    let setup = if members.is_empty() {
        "let values=[];"
    } else {
        "let mut values=Vec::new();"
    };
    format!(
        r#"
    #[doc="Supply indexed fields to constrain a filter. Omitted fields match any value."]
    #[derive(Debug,Clone,Default)]
    pub struct {topics_name}{{{members}}}
    impl {topics_name}{{
        pub fn filter(&self,contract:&sdk::Contract)->sdk::Result<sdk::EventFilter>{{
            {setup}{encode}
            contract.events()?.at({wire:?},{n})?.to_event_filter_raw(&values)
        }}
    }}"#
    )
}
fn event(fields: &[Field], name: &str, doc: &str, wire: &str, n: usize) -> String {
    let members = fields.iter().map(Field::declaration).collect::<String>();
    let init = fields.iter().map(Field::decoded).collect::<String>();
    let binding = if fields.is_empty() {
        "_fields"
    } else {
        "fields"
    };
    format!(
        r#"
    {doc}#[derive(Debug,Clone,PartialEq,Eq)]
    pub struct {name}{{{members}}}
    impl sdk::contract::events::DeclaredEvent for {name}{{
        const NAME:&'static str={wire:?};
        const OCCURRENCE:usize={n};
        fn from_fields({binding}:&sdk::contract::events::NativeEventFields<'_>)->sdk::Result<Self>{{
            Ok(Self{{{init}}})
        }}
    }}
    impl {name}{{
        pub fn from_event(contract:&sdk::Contract,event:&dyn sdk::contract::events::EventSource)->sdk::Result<Self>{{
            contract.events()?.decode_as(event)
        }}
        pub fn try_from_event(contract:&sdk::Contract,event:&dyn sdk::contract::events::EventSource)->sdk::Result<Option<Self>>{{
            contract.events()?.try_decode_as(event)
        }}
    }}"#
    )
}
pub(super) fn render(spec: &Spec, model: &Types<'_>, warnings: &mut Vec<String>) -> Result<String> {
    if spec.events().next().is_none() {
        warnings
            .push("The ABI has no event declarations. The contract may still emit events.".into());
        return Ok(String::new());
    }
    let mut out = String::from("use ::stellar_colibri as sdk;");
    let mut used = BTreeSet::new();
    for (e, b) in spec.events().zip(contract_event_bindings(spec)) {
        let name = unique_type(&b.name, &mut used)?;
        let topics_name = claim_type(format!("{name}Topics"), &mut used);
        if name != b.name {
            warnings.push(format!(
                "Event {} occurrence {} uses {name}.",
                b.name, b.occurrence
            ));
        }
        let fields = model.fields(
            e.params
                .iter()
                .map(|p| (p.doc.as_slice(), p.name.as_slice(), &p.type_)),
            None,
        )?;
        out.push_str(&event(&fields, &name, &docs(&e.doc), &b.name, b.occurrence));
        out.push_str(&topics(&fields, e, &topics_name, &b.name, b.occurrence));
    }
    Ok(out)
}
