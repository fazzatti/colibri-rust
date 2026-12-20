use super::*;
use crate::{ClassicOutcome, LedgerEntries, wrap_sponsorship};
use futures::{StreamExt, TryStreamExt, stream};

/// A sponsor authorized on the channel may sign on its behalf without
/// changing the signer's targets for unrelated concurrent transactions.
#[derive(Clone)]
pub struct ChannelProxySigner {
    channel: AccountId,
    provider: Arc<dyn KeypairSigner>,
}
impl ChannelProxySigner {
    /// Limit an authorized provider’s proxy to a specific channel account.
    pub fn new(channel: AccountId, provider: Arc<dyn KeypairSigner>) -> Self {
        Self { channel, provider }
    }
}
impl Targeted for ChannelProxySigner {
    fn signs_for(&self, address: &ScAddress) -> bool {
        address == &ScAddress::Account(self.channel.clone())
    }
}
impl RawSigner for ChannelProxySigner {
    fn signing_account(&self) -> Result<AccountId> {
        Ok(self.channel.clone())
    }
    fn sign_bytes(&self, bytes: &[u8]) -> Result<[u8; 64]> {
        self.provider.sign_bytes(bytes)
    }
}
#[async_trait]
impl EnvelopeSigner for ChannelProxySigner {
    fn signer_key(&self) -> SignerKey {
        self.provider.signer_key()
    }
    async fn sign_transaction(
        &self,
        tx: &TransactionEnvelope,
        passphrase: &str,
    ) -> Result<TransactionEnvelope> {
        let digest = signer::transaction_hash(tx, passphrase)?;
        if signer::signatures(tx)
            .iter()
            .any(|sig| signer::verify_decorated(&self.signer_key(), &digest, sig))
        {
            return Ok(tx.clone());
        }
        self.provider.sign_transaction(tx, passphrase).await
    }
}
#[async_trait]
impl AuthEntrySigner for ChannelProxySigner {
    async fn sign_auth_entry(
        &self,
        entry: &SorobanAuthorizationEntry,
        until: u32,
        passphrase: &str,
        for_address: Option<&ScAddress>,
    ) -> Result<SorobanAuthorizationEntry> {
        self.provider
            .sign_auth_entry(entry, until, passphrase, for_address)
            .await
    }
}
/// Check for a positive-weight sponsor key. The account thresholds still apply.
pub fn sponsor_can_sign(account: &AccountEntry, sponsor: &AccountId) -> bool {
    let expected = SignerKey::Ed25519(Uint256(crate::strkey::public_key(sponsor)));
    account
        .signers
        .iter()
        .any(|s| s.weight > 0 && s.key == expected)
}
fn ensure_concurrency(concurrency: usize) -> Result<()> {
    if concurrency == 0 {
        return Err(PLG_CHA_004.data(json!({"concurrency":concurrency})));
    }
    Ok(())
}
async fn close_signer(
    ledger: &LedgerEntries,
    sponsor: &NativeAccount,
    channel: &NativeAccount,
) -> Result<Arc<dyn KeypairSigner>> {
    let account = ledger.account(channel.address()).await?;
    if sponsor_can_sign(&account, sponsor.address()) {
        let provider = sponsor.shared_signer()?;
        return Ok(Arc::new(ChannelProxySigner::new(
            channel.address().clone(),
            provider,
        )));
    }
    channel.shared_signer()
}
/// Bound lookup concurrency independently of network submission. The first
/// read error cancels unfinished reads. Successful providers retain input order.
pub async fn resolve_close_signers(
    ledger: &LedgerEntries,
    sponsor: &NativeAccount,
    channels: &[NativeAccount],
    concurrency: usize,
) -> Result<Vec<Arc<dyn KeypairSigner>>> {
    ensure_concurrency(concurrency)?;
    let lookups = stream::iter(
        channels
            .iter()
            .enumerate()
            .map(|(index, channel)| async move {
                close_signer(ledger, sponsor, channel)
                    .await
                    .map(|signer| (index, signer))
            }),
    );
    let mut results = lookups
        .buffer_unordered(concurrency)
        .try_collect::<Vec<_>>()
        .await?;
    results.sort_unstable_by_key(|v| v.0);
    Ok(results.into_iter().map(|v| v.1).collect())
}

fn creation(sponsor: &AccountId, channel: &AccountId, authorize: bool) -> Vec<Operation> {
    let create = Operation {
        source_account: Some(sponsor.clone().into()),
        body: OperationBody::CreateAccount(CreateAccountOp {
            destination: channel.clone(),
            starting_balance: 0,
        }),
    };
    let mut ops = vec![create];
    if authorize {
        let signer = Signer {
            key: SignerKey::Ed25519(Uint256(crate::strkey::public_key(sponsor))),
            weight: 1,
        };
        let set = SetOptionsOp {
            signer: Some(signer),
            ..Default::default()
        };
        ops.push(Operation {
            source_account: Some(channel.clone().into()),
            body: OperationBody::SetOptions(set),
        });
    }
    wrap_sponsorship(sponsor.clone(), channel.clone(), ops)
}
fn missing(name: &str) -> crate::ColibriError {
    PLG_CHA_001.data(json!({"argName":name}))
}
/// Retain this value when retrying or reconciling a submission. Generated
/// master signers are owned by the caller and are never serialized by the SDK.
pub struct ChannelPlan {
    /// New channel accounts with master signers. Preserve them across uncertain
    /// submissions.
    pub channels: Vec<NativeAccount>,
    /// Sponsored operations and capabilities ready for the classic pipeline.
    pub input: TransactionInput,
}
/// Create and close batches of sponsored channel accounts.
#[derive(Clone)]
pub struct ChannelAccounts {
    /// Classic transaction pipeline used for each confirmed batch.
    pub pipeline: crate::ClassicTransactionPipeline,
}
impl Client {
    /// Create a channel manager using this client’s default classic pipeline.
    pub fn channel_accounts(&self) -> ChannelAccounts {
        ChannelAccounts {
            pipeline: self.classic_pipeline(),
        }
    }
}
impl ChannelAccounts {
    async fn execute(&self, input: TransactionInput) -> Result<ClassicOutcome> {
        self.pipeline
            .run_with(&self.pipeline.context(), input)
            .await
            .map_err(|error| {
                if error.domain().is_none() {
                    PLG_CHA_000.caused_by(error)
                } else {
                    pipelines::domain_error(error)
                }
            })
    }
    /// Generate signers and plan sponsored accounts without submitting a transaction.
    pub fn plan(
        sponsor: &NativeAccount,
        count: usize,
        authorize_sponsor: bool,
        mut config: TransactionConfig,
    ) -> Result<ChannelPlan> {
        if !(1..=MAX_CHANNELS_PER_TRANSACTION).contains(&count) {
            return Err(PLG_CHA_002.data(
                json!({"numberOfChannels":count,"min":1,"max":MAX_CHANNELS_PER_TRANSACTION}),
            ));
        }
        let provider = sponsor
            .shared_signer()
            .map_err(|e| missing("sponsor.signer").with_cause(e))?;
        append_signer(&mut config.signers, sponsor.address(), provider);
        let mut channels = Vec::with_capacity(count);
        let mut ops = vec![];
        for _ in 0..count {
            let key = LocalSigner::generate_random();
            let channel = NativeAccount::from(key.clone());
            append_signer(&mut config.signers, channel.address(), Arc::new(key));
            ops.extend(creation(
                sponsor.address(),
                channel.address(),
                authorize_sponsor,
            ));
            channels.push(channel);
        }
        Ok(ChannelPlan {
            channels,
            input: config.operations(ops),
        })
    }
    /// Submit a creation plan and return the new channels after confirmation.
    pub async fn open(
        &self,
        sponsor: &NativeAccount,
        count: usize,
        authorize_sponsor: bool,
        config: TransactionConfig,
    ) -> Result<Vec<NativeAccount>> {
        let plan = Self::plan(sponsor, count, authorize_sponsor, config)?;
        self.execute(plan.input).await.map(|_| plan.channels)
    }
    /// Merge channels back into the sponsor’s account, submitting batches sequentially.
    pub async fn close(
        &self,
        sponsor: &NativeAccount,
        channels: &[NativeAccount],
        config: TransactionConfig,
    ) -> Result<Vec<ClassicOutcome>> {
        self.close_with_concurrency(sponsor, channels, config, MAX_CHANNELS_PER_TRANSACTION)
            .await
    }
    /// Merge at most fifteen channels per transaction. Each subsequent batch
    /// reloads the source sequence after confirmation of the prior one.
    pub async fn close_with_concurrency(
        &self,
        sponsor: &NativeAccount,
        channels: &[NativeAccount],
        mut config: TransactionConfig,
        concurrency: usize,
    ) -> Result<Vec<ClassicOutcome>> {
        ensure_concurrency(concurrency)?;
        let ledger = self.pipeline.client().ledger_entries();
        let mut receipts = vec![];
        for batch in channels.chunks(MAX_CHANNELS_PER_TRANSACTION) {
            let signers = resolve_close_signers(&ledger, sponsor, batch, concurrency).await?;
            let mut current = config.clone();
            let ops = batch
                .iter()
                .zip(signers)
                .map(|(channel, signer)| {
                    append_signer(&mut current.signers, channel.address(), signer);
                    Operation {
                        source_account: Some(channel.address().clone().into()),
                        body: OperationBody::AccountMerge(sponsor.address().clone().into()),
                    }
                })
                .collect::<Vec<_>>();
            receipts.push(self.execute(current.operations(ops)).await?);
            config.sequence = None;
        }
        Ok(receipts)
    }
}
