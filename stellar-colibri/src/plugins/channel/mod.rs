//! Share channel accounts across pipelines. A lease covers all work from
//! input injection through finalization and is returned on cancellation.
use crate::{
    Client, ErrorCode, LocalSigner, NativeAccount, Result, Signers, TransactionConfig,
    TransactionInput, TransactionPlugin, async_trait,
    error::codes::*,
    pipelines::{self, PipelineContext},
    signer::{self, AuthEntrySigner, EnvelopeSigner, KeypairSigner, RawSigner, Targeted},
    xdr::*,
};
use serde_json::json;
use std::sync::Arc;
mod leasing;
mod pool;
mod tools;
pub use pool::*;
pub use tools::*;

/// Stable identifier of the channel-account hook.
pub const CHANNEL_ACCOUNTS_PLUGIN_ID: &str = "ChannelAccountsPlugin";
/// Pipeline IDs eligible for channel-based source substitution.
pub const CHANNEL_ACCOUNTS_PLUGIN_TARGETS: [&str; 2] = [
    pipelines::CLASSIC_TRANSACTION_PIPELINE_ID,
    pipelines::INVOKE_CONTRACT_PIPELINE_ID,
];
/// Maximum number of channels created or merged in a single transaction.
pub const MAX_CHANNELS_PER_TRANSACTION: usize = 15;
/// Restrict the channel plugin to one submission path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelTarget {
    /// Use a channel only for native transactions.
    Classic,
    /// Use a channel only for Soroban invocations.
    Invoke,
}
/// Lease a separate transaction source for each concurrent run. Give operations explicit
/// sources when they must retain the original account.
#[derive(Clone)]
pub struct ChannelAccountsPlugin {
    /// Shared queue of channel accounts and in-flight leases.
    pub pool: ChannelPool,
    /// Optional restriction to one of the two supported graphs.
    pub target: Option<ChannelTarget>,
}
impl ChannelAccountsPlugin {
    /// Create a plugin and register an initial set of accounts.
    pub fn new(channels: impl IntoIterator<Item = NativeAccount>) -> Self {
        Self::with_pool(ChannelPool::new(channels))
    }
    /// Reuse an existing pool, including its limits and active leases.
    pub fn with_pool(pool: ChannelPool) -> Self {
        Self { pool, target: None }
    }
    /// Restrict source replacement to one submission pipeline.
    #[must_use]
    pub fn target(mut self, target: ChannelTarget) -> Self {
        self.target = Some(target);
        self
    }
    /// Whether the plugin operates on this graph ID.
    pub fn targets(&self, pipeline: &str) -> bool {
        match self.target {
            None => CHANNEL_ACCOUNTS_PLUGIN_TARGETS.contains(&pipeline),
            Some(ChannelTarget::Classic) => pipeline == pipelines::CLASSIC_TRANSACTION_PIPELINE_ID,
            Some(ChannelTarget::Invoke) => pipeline == pipelines::INVOKE_CONTRACT_PIPELINE_ID,
        }
    }
    /// Add accounts to the running pool and wake eligible waiters.
    pub fn register_channels(&self, channels: impl IntoIterator<Item = NativeAccount>) {
        self.pool.register(channels)
    }
    /// Snapshot the registered channels, including current allocations.
    pub fn channels(&self) -> Vec<NativeAccount> {
        self.pool.channels()
    }
}
#[async_trait]
impl TransactionPlugin for ChannelAccountsPlugin {
    fn id(&self) -> &str {
        CHANNEL_ACCOUNTS_PLUGIN_ID
    }
    async fn input(
        &self,
        mut input: TransactionInput,
        ctx: &PipelineContext,
    ) -> Result<TransactionInput> {
        if !self.targets(ctx.state().pipeline) {
            return Ok(input);
        }
        let lease = self.pool.acquire(ctx.run_id()).await?;
        let channel = lease.channel();
        let signer = channel.shared_signer()?;
        input.config.source = channel.address().clone().into();
        // Sequence numbers belong to the channel, never to the original source.
        input.config.sequence = None;
        append_signer(&mut input.config.signers, channel.address(), signer);
        pipelines::run_resources(ctx).set(self.pool.storage_key(), lease);
        Ok(input)
    }
}
fn append_signer(set: &mut Signers, address: &AccountId, signer: Arc<dyn KeypairSigner>) {
    let target = ScAddress::Account(address.clone());
    let key = signer.signer_key();
    set.envelopes
        .retain(|s| s.signer_key() != key || !s.signs_for(&target));
    set.envelopes.push(signer.clone());
    if !set.auth.iter().any(|s| s.signs_for(&target)) {
        set.auth.push(signer)
    }
}
