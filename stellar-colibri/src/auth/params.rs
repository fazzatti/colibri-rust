use super::*;

/// Editable contract invocation tree. XDR arguments retain the distinction
/// between symbols, strings, widths of integers, and custom records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvocationParams {
    /// Invoked contract, original function symbol and ordered arguments.
    pub function: InvokeContractArgs,
    /// Nested calls authorized by the same entry, in their original order.
    pub sub_invocations: Vec<Self>,
}
impl InvocationParams {
    /// Construct a contract invocation with an initially empty list of subcalls.
    pub fn new(contract: ScAddress, name: &str, args: Vec<ScVal>) -> Result<Self> {
        let function_name = values::Symbol::new(name)?.into_inner();
        args.try_into()
            .map(|args| Self {
                function: InvokeContractArgs {
                    contract_address: contract,
                    function_name,
                    args,
                },
                sub_invocations: vec![],
            })
            .map_err(Into::into)
    }
    /// Append a child without reordering earlier calls.
    #[must_use]
    pub fn with_child(mut self, child: Self) -> Self {
        self.sub_invocations.push(child);
        self
    }
}
impl TryFrom<&SorobanAuthorizedInvocation> for InvocationParams {
    type Error = crate::ColibriError;
    fn try_from(value: &SorobanAuthorizedInvocation) -> Result<Self> {
        let SorobanAuthorizedFunction::ContractFn(function) = &value.function else {
            return Err(HLP_XDR_17.failure());
        };
        value
            .sub_invocations
            .iter()
            .map(Self::try_from)
            .collect::<Result<_>>()
            .map(|sub_invocations| Self {
                function: function.clone(),
                sub_invocations,
            })
    }
}
impl TryFrom<InvocationParams> for SorobanAuthorizedInvocation {
    type Error = crate::ColibriError;
    fn try_from(value: InvocationParams) -> Result<Self> {
        value
            .sub_invocations
            .into_iter()
            .map(Self::try_from)
            .collect::<Result<Vec<_>>>()
            .and_then(|children| children.try_into().map_err(Into::into))
            .map(|sub_invocations| Self {
                function: SorobanAuthorizedFunction::ContractFn(value.function),
                sub_invocations,
            })
    }
}

/// Legacy address credentials. V2 and delegated credentials must remain
/// typed authorization entries to preserve their signature domain and topology.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthEntryParams {
    /// Original address, nonce, expiration and signature.
    pub credentials: SorobanAddressCredentials,
    /// Call tree bound to the credentials.
    pub root_invocation: InvocationParams,
}
/// Project a legacy address entry into editable contract-call parameters.
pub fn auth_entry_to_params(entry: &SorobanAuthorizationEntry) -> Result<AuthEntryParams> {
    let credentials = match &entry.credentials {
        SorobanCredentials::SourceAccount => return Err(HLP_XDR_18.failure()),
        SorobanCredentials::Address(v) => v.clone(),
        _ => return Err(HLP_XDR_19.failure()),
    };
    InvocationParams::try_from(&entry.root_invocation).map(|root_invocation| AuthEntryParams {
        credentials,
        root_invocation,
    })
}
/// Construct an XDR address authorization from a legacy parameter tree.
pub fn params_to_auth_entry(value: AuthEntryParams) -> Result<SorobanAuthorizationEntry> {
    value
        .root_invocation
        .try_into()
        .map(|root_invocation| SorobanAuthorizationEntry {
            root_invocation,
            credentials: SorobanCredentials::Address(value.credentials),
        })
}
/// Convert a sequence of legacy authorization parameters in order, failing on the first
/// invalid tree.
pub fn params_to_auth_entries(
    entries: impl IntoIterator<Item = AuthEntryParams>,
) -> Result<Vec<SorobanAuthorizationEntry>> {
    entries.into_iter().map(params_to_auth_entry).collect()
}
