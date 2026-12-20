use super::*;
use std::marker::PhantomData;

/// Pair one set of ABI inputs with exactly one return type. Binding generators
/// implement this trait for each non-constructor method.
pub trait MethodInput {
    /// Return type paired with this argument record.
    type Output: SorobanValue;
    /// Original contract function name, independent of Rust naming.
    const NAME: &'static str;
    /// Encode each argument in declaration order.
    fn encode(&self) -> Result<Vec<ScVal>>;
}

/// An encoded contract call, independent of how it will be executed. No RPC
/// runs until `read`, `invoke` or a raw equivalent is awaited.
#[must_use]
#[derive(Clone)]
pub struct BoundMethod<'a, T> {
    contract: &'a Contract,
    name: &'static str,
    call: Result<ContractCall>,
    output: PhantomData<fn() -> T>,
}
impl Contract {
    /// Create an offline call from a statically typed binding or a user
    /// implementation. Check the selected ABI before forwarding raw inputs.
    pub fn method<I: MethodInput>(&self, input: &I) -> BoundMethod<'_, I::Output> {
        let call = input.encode().and_then(|args| {
            self.spec()?.validate_arguments(I::NAME, &args)?;
            self.call(I::NAME, args)
        });
        BoundMethod {
            contract: self,
            name: I::NAME,
            call,
            output: PhantomData,
        }
    }
}
impl<T: SorobanValue> BoundMethod<'_, T> {
    /// Original method symbol even if encoding the call failed.
    pub fn name(&self) -> &'static str {
        self.name
    }
    /// Override the operation source independently of the transaction source.
    pub fn source(mut self, source: impl Into<MuxedAccount>) -> Self {
        self.call = self.call.map(|call| call.source(source));
        self
    }
    /// Attach a preexisting list of address authorizations.
    pub fn with_auth(mut self, entries: Vec<SorobanAuthorizationEntry>) -> Self {
        self.call = self.call.and_then(|call| call.with_auth(entries));
        self
    }
    /// Consume the binding and return the prepared call or its encoding failure.
    pub fn call(self) -> Result<ContractCall> {
        self.call
    }
    /// Extract a host-function operation for composing a transaction offline.
    pub fn operation(self) -> Result<Operation> {
        self.call.map(ContractCall::operation)
    }
    /// Run the simulation and return the original Soroban value.
    pub async fn read_raw(self) -> Result<ScVal> {
        self.call?.read(&self.contract.read_pipe).await
    }
    /// Simulate and decode the result using this method’s associated output type.
    pub async fn read(self) -> Result<T> {
        self.read_raw()
            .await
            .and_then(|value| T::from_scval(&value))
    }
    /// Sign and submit the prepared call, retaining the raw receipt.
    pub async fn invoke_raw(self, config: TransactionConfig) -> Result<Submission> {
        self.call?.invoke(&self.contract.invoke_pipe, config).await
    }
    /// Submit and decode the confirmed return value while preserving the receipt.
    pub async fn invoke(self, config: TransactionConfig) -> Result<Invocation<T>> {
        let name = self.name;
        self.invoke_raw(config)
            .await
            .and_then(|s| s.decode_as(name))
    }
    /// Decode a previous receipt. Does not submit another transaction.
    pub fn decode(&self, submission: Submission) -> Result<Invocation<T>> {
        submission.decode_as(self.name)
    }
}
