use super::*;

/// A call is independent of network I/O. Reuse its native operation with
/// a custom pipeline or sign it later.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractCall {
    /// Target contract address.
    pub contract_id: ContractId,
    /// Exact contract function symbol.
    pub function: ScSymbol,
    /// Positional Soroban arguments.
    pub args: VecM<ScVal>,
    /// Authorization entries to install on the host function.
    pub auth: VecM<SorobanAuthorizationEntry>,
    /// Optional operation source, independent of the transaction source.
    pub source: Option<MuxedAccount>,
}
fn check_arguments(args: &[ScVal]) -> Result<()> {
    args.iter().try_for_each(values::require_contract_value)
}
pub(super) fn arguments(args: Vec<ScVal>) -> Result<VecM<ScVal>> {
    check_arguments(&args)?;
    args.try_into().map_err(Into::into)
}
pub(super) fn host_function(
    host_function: HostFunction,
    auth: VecM<SorobanAuthorizationEntry>,
    source_account: Option<MuxedAccount>,
) -> Operation {
    Operation {
        source_account,
        body: OperationBody::InvokeHostFunction(InvokeHostFunctionOp {
            host_function,
            auth,
        }),
    }
}
impl ContractCall {
    /// Build a call from a contract ID, a bounded function name and positional arguments.
    pub fn new(contract_id: ContractId, function: &str, args: Vec<ScVal>) -> Result<Self> {
        let function = Symbol::new(function)?.into_inner();
        arguments(args).map(|args| Self {
            contract_id,
            function,
            args,
            auth: Default::default(),
            source: None,
        })
    }
    /// Set the source of the host-function operation.
    #[must_use]
    pub fn source(mut self, source: impl Into<MuxedAccount>) -> Self {
        self.source = Some(source.into());
        self
    }
    /// Replace the authorization list after checking its XDR length.
    pub fn with_auth(mut self, auth: Vec<SorobanAuthorizationEntry>) -> Result<Self> {
        auth.try_into()
            // Move the whole call into the closure. Field-by-field capture of
            // XDR's default VecM bound triggers a rustc 1.93.0 compiler error.
            .map(|auth| {
                self.auth = auth;
                self
            })
            .map_err(Into::into)
    }
    /// Consume the call and return a native host-function operation.
    pub fn operation(self) -> Operation {
        let call = InvokeContractArgs {
            contract_address: ScAddress::Contract(self.contract_id),
            function_name: self.function,
            args: self.args,
        };
        host_function(HostFunction::InvokeContract(call), self.auth, self.source)
    }
    /// Simulate this operation through the supplied pipeline and return its raw value.
    pub async fn read(self, pipeline: &ReadFromContractPipeline) -> Result<ScVal> {
        pipeline.run(self.operation().into()).await
    }
    /// Submit through the supplied invocation pipeline and retain the confirmed receipt.
    pub async fn invoke(
        self,
        pipeline: &InvokeContractPipeline,
        config: TransactionConfig,
    ) -> Result<Submission> {
        pipeline.run(config.operation(self.operation())).await
    }
}

/// Encode named arguments, simulate and decode the result using the same specification.
pub async fn read_contract(
    pipeline: &ReadFromContractPipeline,
    contract: &ContractId,
    spec: &Spec,
    method: &str,
    args: &Value,
) -> Result<Value> {
    let args = spec.encode_arguments(method, args)?;
    let call = ContractCall::new(contract.clone(), method, args)?;
    let value = call.read(pipeline).await?;
    spec.decode_result(method, &value)
}
/// Typed invocation return value accompanied by its confirmed transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation<T> {
    /// Full receipt with the raw return value and ledger evidence.
    pub submission: Submission,
    /// Decoded return value, absent if the transaction supplied none.
    pub value: Option<T>,
}
/// Decoding failed **after** confirmation. Keep the receipt available for
/// inspection so recovery never needs to repeat a successful transaction.
#[derive(Debug, Clone, thiserror::Error)]
#[error("Unable to decode the confirmed return value of {method}")]
pub struct InvocationDecodeError {
    /// Method whose confirmed return value failed to decode.
    pub method: String,
    /// Confirmed receipt. Do not resubmit just to retry decoding.
    pub submission: Submission,
    /// Original decoder error.
    #[source]
    pub cause: ColibriError,
}
impl Submission {
    /// Decode an optional return value locally, retaining the receipt even on failure.
    pub fn decode_with<T>(
        self,
        method: &str,
        decode: impl FnOnce(&ScVal) -> Result<T>,
    ) -> Result<Invocation<T>> {
        match self.return_value.as_ref().map(decode).transpose() {
            Ok(value) => Ok(Invocation {
                submission: self,
                value,
            }),
            Err(cause) => {
                let data = json!({"method":method,"hash":self.hash,"ledger":self.ledger,"response":self.response.raw});
                Err(CONTR_021.data(data).with_cause(InvocationDecodeError {
                    method: method.to_owned(),
                    submission: self,
                    cause,
                }))
            }
        }
    }
    /// Decode a confirmed return value using the requested Soroban type.
    pub fn decode_as<T: SorobanValue>(self, method: &str) -> Result<Invocation<T>> {
        self.decode_with(method, T::from_scval)
    }
}
impl Contract {
    /// Create an unsent call using positional protocol values.
    pub fn call(&self, method: &str, args: Vec<ScVal>) -> Result<ContractCall> {
        ContractCall::new(self.id()?.clone(), method, args)
    }
    /// Encode named arguments against the current spec and prepare a call.
    pub fn encode_call(&self, method: &str, args: &Value) -> Result<ContractCall> {
        let id = self.id()?.clone();
        let args = self.spec()?.encode_arguments(method, args)?;
        ContractCall::new(id, method, args)
    }
    /// Simulate positionally encoded arguments without requiring a local ABI.
    pub async fn read_raw(&self, method: &str, args: Vec<ScVal>) -> Result<ScVal> {
        self.call(method, args)?.read(&self.read_pipe).await
    }
    /// Simulate positional arguments and decode to `T` without a local spec.
    pub async fn read_as<T: SorobanValue>(&self, method: &str, args: Vec<ScVal>) -> Result<T> {
        self.read_raw(method, args)
            .await
            .and_then(|value| T::from_scval(&value))
    }
    /// Use the configured spec for both named argument encoding and simulated result
    /// decoding.
    pub async fn read(&self, method: &str, args: &Value) -> Result<Value> {
        read_contract(&self.read_pipe, self.id()?, self.spec()?, method, args).await
    }
    /// Submit positional Soroban arguments and return the confirmed receipt.
    pub async fn invoke_raw(
        &self,
        method: &str,
        args: Vec<ScVal>,
        config: TransactionConfig,
    ) -> Result<Submission> {
        self.call(method, args)?
            .invoke(&self.invoke_pipe, config)
            .await
    }
    /// Submit positional arguments and decode the optional result into a native type.
    pub async fn invoke_as<T: SorobanValue>(
        &self,
        method: &str,
        args: Vec<ScVal>,
        config: TransactionConfig,
    ) -> Result<Invocation<T>> {
        self.invoke_raw(method, args, config)
            .await
            .and_then(|s| s.decode_as(method))
    }
    /// Encode named arguments against the loaded spec and submit a signed transaction.
    pub async fn invoke(
        &self,
        method: &str,
        args: &Value,
        config: TransactionConfig,
    ) -> Result<Submission> {
        self.encode_call(method, args)?
            .invoke(&self.invoke_pipe, config)
            .await
    }
    /// Decode a previous receipt using the current spec, without making another request.
    pub fn decode_invocation_result(
        &self,
        method: &str,
        submission: Submission,
    ) -> Result<Invocation<Value>> {
        submission.decode_with(method, |v| self.spec()?.decode_result(method, v))
    }
}
