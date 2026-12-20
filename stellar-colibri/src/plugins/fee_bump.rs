use crate::{
    Client, LocalSigner, Result, Signers, TransactionPlugin, async_trait,
    pipelines::{FeeBumpPipeline, FeeBumpSteps, PipelineContext},
    steps::SendTransactionInput,
    xdr::*,
};

/// Stable hook ID for an independent outer fee payer.
pub const FEE_BUMP_PLUGIN_ID: &str = "FeeBumpPlugin";
/// Submission stage where the plugin wraps the transaction.
pub const FEE_BUMP_PLUGIN_TARGET: &str = crate::steps::SEND_TRANSACTION_STEP_ID;

/// An independent payer signs only the outer envelope. The bid is in
/// stroops per operation, including the extra fee-bump operation.
#[derive(Clone)]
pub struct FeeBumpConfig {
    /// Outer fee source, possibly muxed.
    pub source: MuxedAccount,
    /// Bid per operation in stroops, including the extra wrapping operation.
    pub base_fee: u64,
    /// Capabilities authorized to sign for the fee payer.
    pub signers: Signers,
}
impl FeeBumpConfig {
    /// Configure an explicit payer, bid and signers.
    pub fn new(
        source: impl Into<MuxedAccount>,
        base_fee: u64,
        signers: impl Into<Signers>,
    ) -> Self {
        Self {
            source: source.into(),
            base_fee,
            signers: signers.into(),
        }
    }
    /// Use the supplied local signer as the fee source.
    pub fn signed_by(payer: &LocalSigner, base_fee: u64) -> Self {
        Self::new(payer.public_key(), base_fee, payer.clone())
    }
}
/// Independent payer and signed inner transaction for a fee-bump run.
#[derive(Clone)]
pub struct FeeBumpInput {
    /// Payer’s bid and credentials.
    pub config: FeeBumpConfig,
    /// Already signed inner transaction.
    pub transaction: TransactionEnvelope,
}
/// Wrap and sign an outer envelope immediately before submission.
#[derive(Clone)]
pub struct FeeBumpPlugin {
    /// Payer and signing policy.
    pub config: FeeBumpConfig,
    /// Replaceable stages of the nested fee-bump graph.
    pub steps: FeeBumpSteps,
}
impl FeeBumpPlugin {
    /// Construct a plugin with the default fee-bump graph.
    pub fn new(config: FeeBumpConfig) -> Self {
        Self {
            config,
            steps: Default::default(),
        }
    }
    /// Use one local fee payer and the supplied per-operation bid.
    pub fn signed_by(payer: &LocalSigner, base_fee: u64) -> Self {
        Self::new(FeeBumpConfig::signed_by(payer, base_fee))
    }
    /// Instantiate the plugin’s stages against an explicit client.
    pub fn pipeline(&self, client: Client) -> FeeBumpPipeline {
        let mut p = client.fee_bump_pipeline();
        p.steps = self.steps.clone();
        p
    }
    /// Create and sign the outer transaction without broadcasting it.
    pub async fn wrap(
        &self,
        client: &Client,
        transaction: TransactionEnvelope,
    ) -> Result<TransactionEnvelope> {
        self.pipeline(client.clone())
            .run(FeeBumpInput {
                transaction,
                config: self.config.clone(),
            })
            .await
    }
}
#[async_trait]
impl TransactionPlugin for FeeBumpPlugin {
    fn id(&self) -> &str {
        FEE_BUMP_PLUGIN_ID
    }
    async fn before_send(
        &self,
        mut input: SendTransactionInput,
        _: &PipelineContext,
    ) -> Result<SendTransactionInput> {
        input.transaction = self.wrap(&input.client, input.transaction).await?;
        Ok(input)
    }
}
