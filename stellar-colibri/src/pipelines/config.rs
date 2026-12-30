use super::*;
/// All transaction decisions stay explicit. The default transaction fee is
/// charged per operation. The source sequence is looked up unless supplied.
///
/// [Self::signed_by] uses the supplied signer for the source. Use [Self::new]
/// and [Self::with_signers] when the source and signing providers differ.
/// [Self::operations] prepares a batch locally. Submitting through `Client::classic`
/// attempts the operations in order and can charge a fee even on included failure.
///
/// ```rust
/// use stellar_colibri::{Client, LocalSigner, NetworkConfig, Result, TransactionConfig};
///
/// fn main() -> Result<()> {
///     let client = Client::new(NetworkConfig::testnet())?;
///     let source = LocalSigner::generate_random();
///     let recipient = LocalSigner::generate_random().public_key();
///     let xlm = client.native_xlm();
///     let first = xlm.transfer_operation(recipient.clone(), "1", None)?;
///     let second = xlm.transfer_operation(recipient, "0.25", None)?;
///     let batch = TransactionConfig::signed_by(&source).timeout(60).operations([first, second]);
///     assert_eq!(batch.operations.len(), 2);
///     assert_eq!(batch.config.sequence, None);
///     Ok(())
/// }
/// ```
#[derive(Clone)]
pub struct TransactionConfig {
    /// Source account for both sequence and fees before plugins run.
    pub source: MuxedAccount,
    /// Current source sequence, or `None` for an RPC lookup.
    pub sequence: Option<i64>,
    /// Base, inclusion or maximum bid in stroops.
    pub fee: TransactionFee,
    /// Capabilities available for this transaction and its authorization entries.
    pub signers: Signers,
    /// Memo to sign with the transaction.
    pub memo: Memo,
    /// Validity window, sequence constraints and additional signer keys.
    pub preconditions: TransactionPreconditions,
    /// Optional Soroban budget adjustments. Classic pipelines reject this field.
    pub resources: Option<TransactionResources>,
    /// Authorization expiry and unsigned-entry handling.
    pub auth: AuthOptions,
    /// Recording settings for a contract invocation.
    pub simulation: SimulationOptions,
    /// Confirmation deadline and poll interval.
    pub send: SendOptions,
}
impl TransactionConfig {
    /// Start with a source account and no signers.
    pub fn new(source: impl Into<MuxedAccount>) -> Self {
        Self {
            source: source.into(),
            sequence: None,
            fee: TransactionFee::default(),
            memo: Memo::None,
            signers: Signers::default(),
            preconditions: Default::default(),
            resources: None,
            auth: Default::default(),
            simulation: Default::default(),
            send: Default::default(),
        }
    }
    /// Use a native account's address and shared signing provider for both
    /// envelope and Soroban authorization. Address-only accounts require an
    /// explicit signer via `new` and `with_signers` instead.
    pub fn from_account(account: &crate::NativeAccount) -> crate::Result<Self> {
        let signer = account.shared_signer()?;
        let signers = Signers {
            envelopes: vec![signer.clone()],
            auth: vec![signer],
            ..Default::default()
        };
        Ok(Self::new(account.address().clone()).with_signers(signers))
    }
    /// Use one local signer for the source, envelope and Soroban authorizations.
    pub fn signed_by(signer: &LocalSigner) -> Self {
        Self::new(signer.public_key()).with_signers(signer.clone())
    }
    /// Replace the entire signer set with the supplied capabilities.
    #[must_use]
    pub fn with_signers(mut self, signers: impl Into<Signers>) -> Self {
        self.signers = signers.into();
        self
    }
    /// Use the source’s current sequence, before the builder increments it.
    #[must_use]
    pub fn sequence(mut self, sequence: i64) -> Self {
        self.sequence = Some(sequence);
        self
    }
    /// Replace the bid policy for construction and assembly.
    #[must_use]
    pub fn fee(mut self, fee: TransactionFee) -> Self {
        self.fee = fee;
        self
    }
    /// Set the number of seconds from construction until expiry.
    #[must_use]
    pub fn timeout(mut self, seconds: u64) -> Self {
        self.preconditions.timeout_seconds = Some(seconds);
        self
    }
    /// Require an additional envelope signer. Supply the capability separately.
    #[must_use]
    pub fn extra_signer(mut self, key: SignerKey) -> Self {
        self.preconditions.extra_signers.push(key);
        self
    }
    /// Set the transaction memo.
    #[must_use]
    pub fn memo(mut self, memo: Memo) -> Self {
        self.memo = memo;
        self
    }
    /// Set contract resource adjustments applied during final assembly.
    #[must_use]
    pub fn resources(mut self, resources: TransactionResources) -> Self {
        self.resources = Some(resources);
        self
    }
    /// Create a pipeline input with one operation.
    pub fn operation(self, operation: Operation) -> TransactionInput {
        self.operations([operation])
    }
    /// Collect operations in the order the transaction should execute them.
    pub fn operations(self, operations: impl IntoIterator<Item = Operation>) -> TransactionInput {
        TransactionInput {
            config: self,
            operations: operations.into_iter().collect(),
        }
    }
}
/// Common input to native and contract submission pipelines.
#[derive(Clone)]
pub struct TransactionInput {
    /// Source, credentials, fees and execution policy.
    pub config: TransactionConfig,
    /// Ordered native operations or a single host-function invocation.
    pub operations: Vec<Operation>,
}
impl TransactionInput {
    /// Project build-time fields and leave Soroban data for the simulation and assembly
    /// stages.
    pub fn builder(&self) -> TransactionBuilder {
        TransactionBuilder {
            source: self.config.source.clone(),
            sequence: self.config.sequence,
            operations: self.operations.clone(),
            fee: self.config.fee,
            memo: self.config.memo.clone(),
            preconditions: self.config.preconditions.clone(),
            soroban_data: None,
        }
    }
}
/// Input to the native transaction pipeline.
pub type ClassicTransactionInput = TransactionInput;
/// Input to the Soroban invocation pipeline.
pub type InvokeContractInput = TransactionInput;
/// Simulation-only request, requiring no signing capabilities.
#[derive(Clone, Debug)]
pub struct ReadFromContractInput {
    /// Operations to include in the simulated transaction.
    pub operations: Vec<Operation>,
    /// Optional transaction source. A temporary key is used when omitted.
    pub source: Option<MuxedAccount>,
}
impl ReadFromContractInput {
    /// Start a read with a single operation.
    pub fn new(operations: impl IntoIterator<Item = Operation>) -> Self {
        Self {
            operations: operations.into_iter().collect(),
            source: None,
        }
    }
    /// Set an explicit source for simulation, for example to match caller identity.
    pub fn source(mut self, source: impl Into<MuxedAccount>) -> Self {
        self.source = Some(source.into());
        self
    }
}
impl From<Operation> for ReadFromContractInput {
    fn from(operation: Operation) -> Self {
        Self::new([operation])
    }
}
