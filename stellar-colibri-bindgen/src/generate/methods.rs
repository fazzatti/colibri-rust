use super::*;

pub(super) struct Methods {
    pub client: String,
    pub args: String,
}
fn parameters(fields: &[Field]) -> String {
    fields
        .iter()
        .map(|f| format!("{}: {},", f.name, f.ty))
        .collect()
}
fn names(fields: &[Field]) -> String {
    fields.iter().map(|f| format!("{},", f.name)).collect()
}
fn signature(fields: &[Field]) -> String {
    // The ABI names and their order are significant. The struct is also
    // available for applications that prefer explicit field names.
    let args = fields
        .iter()
        .map(Field::encoded)
        .collect::<Vec<_>>()
        .join(",");
    format!("Ok(vec![{args}])")
}
fn declare(input: &str, fields: &[Field]) -> String {
    let members = fields.iter().map(Field::declaration).collect::<String>();
    format!("#[derive(Debug,Clone,PartialEq,Eq)]pub struct {input}{{{members}}}")
}
fn constructor(rendered: &mut Methods, doc: &str, fields: &[Field]) {
    rendered.args.push_str(&format!(
        "{doc}{}impl ConstructorArgs{{
        pub fn encode(&self)->sdk::Result<Vec<sdk::ScVal>>{{{}}}
        pub fn options(&self)->sdk::Result<sdk::DeployOptions>{{
            self.encode().map(|v|sdk::DeployOptions::default().raw_constructor(v))
        }}
    }}",
        declare("ConstructorArgs", fields),
        signature(fields)
    ));
    rendered.client.push_str(&format!(
        "{doc}pub fn constructor({})->sdk::Result<sdk::DeployOptions>{{
        super::methods::ConstructorArgs{{{}}}.options()
    }}",
        parameters(fields),
        names(fields)
    ));
}
fn method(
    rendered: &mut Methods,
    binding: &MethodBinding,
    doc: &str,
    fields: &[Field],
    output: &str,
) {
    let MethodBinding {
        name,
        method,
        input,
        constant,
        ..
    } = binding;
    rendered.args.push_str(&format!(
        r#"
        {doc}pub const {constant}:&str={name:?};
        {docs}impl sdk::MethodInput for {input}{{
            type Output={output};
            const NAME:&'static str={constant};
            fn encode(&self)->sdk::Result<Vec<sdk::ScVal>>{{{encode}}}
        }}"#,
        docs = declare(input, fields),
        encode = signature(fields)
    ));
    rendered.client.push_str(&format!(
        r#"
        {doc}#[doc=""]
        #[doc="Build a typed method. Choose `read` to simulate or `invoke` to submit."]
        pub fn {method}(&self,{params})->sdk::BoundMethod<'_,{output}>{{
            self.contract.method(&super::methods::{input}{{{names}}})
        }}"#,
        params = parameters(fields),
        names = names(fields)
    ));
}
pub(super) fn render(
    spec: &Spec,
    model: &Types<'_>,
    bindings: &[MethodBinding],
) -> Result<Methods> {
    let mut rendered = Methods {
        client: String::new(),
        args: String::new(),
    };
    let mut bindings = bindings.iter();
    for f in spec.functions() {
        if rendered.args.is_empty() {
            rendered.args.push_str("use ::stellar_colibri as sdk;");
        }
        let doc = docs(&f.doc);
        let fields = model.fields(
            f.inputs
                .iter()
                .map(|p| (p.doc.as_slice(), p.name.as_slice(), &p.type_)),
            None,
        )?;
        if f.name.0.as_slice() == b"__constructor" {
            constructor(&mut rendered, &doc, &fields);
        } else {
            let output = model.rust(f.outputs.first().unwrap_or(&T::Void), None)?;
            let binding = bindings.next().expect("every callable has a binding");
            method(&mut rendered, binding, &doc, &fields, &output);
        }
    }
    Ok(rendered)
}
pub(super) fn client(name: &str, methods: &str) -> String {
    format!(
        r#"
    use ::stellar_colibri as sdk;
    #[doc="Typed client with access to the original pipelines and raw contract."]
    #[derive(Clone)]
    pub struct {name}{{pub contract:sdk::Contract}}
    impl {name}{{
        pub fn new(client:sdk::Client,source:sdk::ContractSource)->sdk::Result<Self>{{
            Self::from_contract(sdk::Contract::new(client,source))
        }}
        pub fn from_id(client:sdk::Client,id:sdk::ContractId)->sdk::Result<Self>{{
            Self::from_contract(client.contract(id))
        }}
        pub fn from_wasm(client:sdk::Client,wasm:impl AsRef<[u8]>)->sdk::Result<Self>{{
            Self::from_contract(client.wasm(wasm))
        }}
        #[doc="Install this ABI and retain the caller's client, plugins and pipelines."]
        pub fn from_contract(contract:sdk::Contract)->sdk::Result<Self>{{
            Ok(Self{{contract:contract.with_spec(super::constants::spec()?)}})
        }}
        #[doc="Error matching is explicit. An existing matcher keeps ownership."]
        pub async fn with_errors(mut self,scope:impl Into<sdk::contract::ErrorScope>)->sdk::Result<Self>{{
            self.contract.load_contract_errors(scope).await?;
            Ok(self)
        }}
        #[doc="Install a custom error map on the read and invocation pipelines."]
        pub fn with_error_map(mut self,scope:impl Into<sdk::contract::ErrorScope>,errors:sdk::plugins::ContractErrorMap)->sdk::Result<Self>{{
            self.contract.install_error_map(scope,errors)?;
            Ok(self)
        }}
        pub fn bind_method<I:sdk::MethodInput>(&self,input:&I)->sdk::BoundMethod<'_,I::Output>{{
            self.contract.method(input)
        }}
        pub fn into_contract(self)->sdk::Contract{{self.contract}}
        {methods}
    }}
    impl ::std::ops::Deref for {name}{{
        type Target=sdk::Contract;
        fn deref(&self)->&Self::Target{{&self.contract}}
    }}
    impl ::std::ops::DerefMut for {name}{{
        fn deref_mut(&mut self)->&mut Self::Target{{&mut self.contract}}
    }}"#
    )
}
