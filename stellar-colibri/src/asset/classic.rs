use super::*;
use crate::{
    Amount, ClassicOutcome, ClassicTransactionPipeline, ColibriError, NetworkConfig,
    TransactionPlugin, claimable_balance,
    ledger::{Entry, keys},
};
use std::fmt;

/// An optional operation source is independent from the envelope payer.
#[derive(Clone)]
pub struct ClassicInvocation {
    /// Transaction source, credentials and submission policy.
    pub config: TransactionConfig,
    /// Optional operation source, independent of the transaction source.
    pub source: Option<MuxedAccount>,
}
impl From<TransactionConfig> for ClassicInvocation {
    fn from(config: TransactionConfig) -> Self {
        Self {
            config,
            source: None,
        }
    }
}
impl TransactionConfig {
    /// Choose an explicit source for the native operation without changing its fee payer.
    pub fn operation_source(self, source: impl Into<MuxedAccount>) -> ClassicInvocation {
        ClassicInvocation {
            config: self,
            source: Some(source.into()),
        }
    }
}
impl ClassicInvocation {
    /// Borrow the operation source or fall back to the configured transaction source.
    pub fn source(&self) -> &MuxedAccount {
        self.source.as_ref().unwrap_or(&self.config.source)
    }
    /// Bind the effective operation source before a channel plugin can change the
    /// transaction source.
    pub fn operation(self, body: OperationBody) -> crate::TransactionInput {
        let op = Operation {
            source_account: Some(self.source().clone()),
            body,
        };
        self.config.operation(op)
    }
    fn default_issuer(mut self, asset: &StellarAsset, code: ErrorCode) -> Result<Self> {
        let issuer = asset.require_issuer(code)?;
        self.source.get_or_insert_with(|| issuer.into());
        Ok(self)
    }
}

/// Use decimal strings or a previously validated amount. Integers must use
/// `Amount::from_stroops` explicitly to make their scale unambiguous.
pub trait ClassicAmount {
    /// Convert a validated amount or decimal string to classic asset units.
    fn amount(self) -> Result<Amount>;
}
impl ClassicAmount for Amount {
    fn amount(self) -> Result<Amount> {
        Ok(self)
    }
}
impl ClassicAmount for &str {
    fn amount(self) -> Result<Amount> {
        self.parse()
    }
}
impl ClassicAmount for String {
    fn amount(self) -> Result<Amount> {
        self.parse()
    }
}

pub(crate) fn units(value: impl ClassicAmount, allow_zero: bool, code: ErrorCode) -> Result<i64> {
    let amount = value.amount().map_err(|e| code.caused_by(e))?;
    if amount == Amount::ZERO && !allow_zero {
        return Err(code.error("Amount must be positive"));
    }
    Ok(amount.stroops())
}
/// Requested trustline flag changes. Leave a field unset to preserve its current bit.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub struct TrustlineFlags {
    /// Allow ordinary transfers on this trustline.
    pub authorized: Option<bool>,
    /// Allow outstanding liabilities to be maintained without full authorization.
    pub maintain_liabilities: Option<bool>,
    /// Select the trustline clawback flag, subject to the issuer’s ledger permissions.
    pub clawback_enabled: Option<bool>,
}
impl TrustlineFlags {
    /// Return the set and clear bitmasks, rejecting simultaneous full and limited
    /// authorization.
    pub fn masks(self) -> Result<(u32, u32)> {
        if self.authorized == Some(true) && self.maintain_liabilities == Some(true) {
            return Err(STAS_008.failure());
        }
        let mut set = 0;
        let mut clear = 0;
        for (value, flag) in [
            (self.authorized, TrustLineFlags::AuthorizedFlag),
            (
                self.maintain_liabilities,
                TrustLineFlags::AuthorizedToMaintainLiabilitiesFlag,
            ),
            (
                self.clawback_enabled,
                TrustLineFlags::TrustlineClawbackEnabledFlag,
            ),
        ] {
            match value {
                Some(true) => set |= flag as u32,
                Some(false) => clear |= flag as u32,
                None => {}
            }
        }
        Ok((set, clear))
    }
}
/// A native or issued asset with typed ledger reads and classic operations.
#[derive(Clone)]
pub struct StellarAsset {
    /// Customizable submission pipeline shared by the asset’s native operations.
    pub transaction_pipe: ClassicTransactionPipeline,
    client: Client,
    asset: Asset,
}
impl fmt::Display for StellarAsset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&canonical(&self.asset))
    }
}
fn read_error(e: ColibriError, code: ErrorCode) -> ColibriError {
    if e.code.starts_with("LDE_") {
        e
    } else {
        code.caused_by(e)
    }
}
impl Client {
    /// Bind a protocol asset to this network.
    pub fn asset(&self, asset: Asset) -> StellarAsset {
        StellarAsset::from_asset(self.clone(), asset)
    }
    /// Select the network’s native XLM.
    pub fn native_xlm(&self) -> StellarAsset {
        self.asset(Asset::Native)
    }
    /// Bind a deployed contract to the SEP-41 token interface.
    pub fn token(&self, id: ContractId) -> Sep41TokenContract {
        Sep41TokenContract::new(self.clone(), id)
    }
}
impl StellarAsset {
    /// Construct an issued asset from its code and issuer or use `XLM` with `native`.
    pub fn new(client: Client, code: &str, issuer: &str) -> Result<Self> {
        if issuer == "native" {
            if code != "XLM" {
                return Err(STAS_013.failure());
            }
            return Ok(client.native_xlm());
        }
        let id = issuer.parse().map_err(|e| STAS_001.caused_by(e))?;
        issued_asset(code, id).map(|asset| client.asset(asset))
    }
    /// Reuse an existing client and an already decoded XDR asset.
    pub fn from_asset(client: Client, asset: Asset) -> Self {
        Self {
            transaction_pipe: client.classic_pipeline(),
            client,
            asset,
        }
    }
    /// Create an RPC client and bind the supplied asset.
    pub fn from_network(network: NetworkConfig, asset: Asset) -> Result<Self> {
        if network.rpc_url().is_none() {
            return Err(STAS_002.failure());
        }
        Client::new(network)
            .map(|c| c.asset(asset))
            .map_err(|e| STAS_003.caused_by(e))
    }
    /// Construct the network’s native asset client.
    pub fn native_xlm(client: Client) -> Self {
        client.native_xlm()
    }
    /// Parse a SEP-11 asset and bind it to this client.
    pub fn from_canonical(client: Client, text: &str) -> Result<Self> {
        parse_canonical(text).map(|a| client.asset(a))
    }
    /// Attach a transaction plugin to this asset’s submission pipeline.
    #[must_use]
    pub fn with_plugin(mut self, plugin: impl TransactionPlugin + 'static) -> Self {
        self.transaction_pipe = self.transaction_pipe.with_plugin(plugin);
        self
    }
    /// Borrow the network client used for ledger reads.
    pub fn client(&self) -> &Client {
        &self.client
    }
    /// Borrow the underlying XDR asset.
    pub fn asset(&self) -> &Asset {
        &self.asset
    }
    /// Whether this asset is native XLM.
    pub fn is_native(&self) -> bool {
        self.asset == Asset::Native
    }
    /// Return the unpadded code or `XLM` for the native asset.
    pub fn code(&self) -> String {
        asset_code(&self.asset)
    }
    /// The classic asset code, exposed under the token metadata name.
    pub fn symbol(&self) -> String {
        self.code()
    }
    /// Borrow the issuing account. Native XLM has no issuer.
    pub fn issuer(&self) -> Option<&AccountId> {
        asset_issuer(&self.asset)
    }
    fn require_issuer(&self, code: ErrorCode) -> Result<AccountId> {
        self.issuer().cloned().ok_or_else(|| code.failure())
    }
    /// Classic assets always use seven fractional digits.
    pub fn decimals(&self) -> u32 {
        7
    }
    /// Parse a nonnegative classic decimal amount with checked precision.
    pub fn parse_amount(&self, amount: &str) -> Result<Amount> {
        amount.parse()
    }
    /// Render a classic amount without insignificant trailing zeros.
    pub fn format_amount(&self, amount: Amount) -> String {
        amount.to_string()
    }
    /// Derive this asset’s contract client on the same network without deploying it.
    pub fn to_contract(&self) -> Result<StellarAssetContract> {
        StellarAssetContract::from_asset(self.client.clone(), self.asset.clone())
            .map_err(|e| STAS_018.caused_by(e))
    }
    /// Read the issuer’s account or return `None` for XLM.
    pub async fn get_issuer(&self) -> Result<Option<Entry<AccountEntry>>> {
        let Some(issuer) = self.issuer() else {
            return Ok(None);
        };
        self.client
            .ledger_entries()
            .account(issuer)
            .await
            .map(Some)
            .map_err(|e| read_error(e, STAS_011))
    }
    /// Look up an optional trustline. XLM is held directly on the account.
    pub async fn get_trustline(&self, id: &AccountId) -> Result<Option<Entry<TrustLineEntry>>> {
        if self.is_native() {
            return Ok(None);
        }
        let key = keys::trustline(id, trustline_asset(&self.asset));
        self.client
            .ledger_entries()
            .get(key)
            .await
            .map_err(|e| read_error(e, STAS_012))
    }
    async fn holdings(&self, id: &AccountId) -> Result<(i64, bool)> {
        if self.issuer() == Some(id) {
            return Err(STAS_015.failure());
        }
        if self.is_native() {
            return self
                .client
                .ledger_entries()
                .account(id)
                .await
                .map(|e| (e.balance, true))
                .map_err(|e| read_error(e, STAS_017));
        }
        let line = self
            .get_trustline(id)
            .await?
            .ok_or_else(|| STAS_016.failure())?;
        Ok((line.balance, line.flags().authorized))
    }
    /// Returns integer stroops, including the account reserve.
    pub async fn balance(&self, id: &AccountId) -> Result<i64> {
        self.holdings(id).await.map(|s| s.0)
    }
    /// Check the trustline’s transfer permission or confirm that the native account
    /// exists.
    pub async fn authorized(&self, id: &AccountId) -> Result<bool> {
        self.holdings(id).await.map(|s| s.1)
    }
    async fn submit(
        &self,
        body: OperationBody,
        params: ClassicInvocation,
    ) -> Result<ClassicOutcome> {
        self.transaction_pipe.run(params.operation(body)).await
    }
    /// Build one trustline operation for a batch or a sponsored reserve.
    /// Omit the operation source to inherit the transaction source.
    pub fn change_trust_operation(
        &self,
        limit: impl ClassicAmount,
        source: Option<MuxedAccount>,
    ) -> Result<Operation> {
        if self.is_native() {
            return Err(STAS_004.failure());
        }
        let limit = units(limit, true, STAS_005)?;
        Ok(Operation {
            source_account: source,
            body: OperationBody::ChangeTrust(ChangeTrustOp {
                line: change_trust_asset(&self.asset),
                limit,
            }),
        })
    }
    /// Submit a trustline limit change. A zero limit requests removal.
    pub async fn change_trust(
        &self,
        limit: impl ClassicAmount,
        params: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        let operation = self.change_trust_operation(limit, None)?;
        self.submit(operation.body, params.into()).await
    }
    /// Build a payment without submitting it. A muxed destination and source
    /// retain their independent IDs in the resulting XDR.
    ///
    /// The display amount is converted to integer stroops. Pass `None` to inherit
    /// the transaction source. An explicit operation source can require an extra
    /// signature. Build operations first to include several payments in a batch.
    /// Use [Self::transfer] when the payment should be submitted immediately.
    ///
    /// ```rust
    /// use stellar_colibri::{Client, LocalSigner, NetworkConfig, Result, xdr::OperationBody};
    ///
    /// fn main() -> Result<()> {
    ///     let client = Client::new(NetworkConfig::testnet())?;
    ///     let receiver = LocalSigner::generate_random().public_key();
    ///     let op = client.native_xlm().transfer_operation(receiver.clone(), "1.25", None)?;
    ///     let OperationBody::Payment(payment) = op.body else { unreachable!() };
    ///     assert_eq!(payment.amount, 12_500_000);
    ///     assert_eq!(payment.destination, receiver.into());
    ///     assert!(op.source_account.is_none());
    ///     Ok(())
    /// }
    /// ```
    pub fn transfer_operation(
        &self,
        to: impl Into<MuxedAccount>,
        amount: impl ClassicAmount,
        source: Option<MuxedAccount>,
    ) -> Result<Operation> {
        let amount = units(amount, false, STAS_006)?;
        let payment = PaymentOp {
            destination: to.into(),
            asset: self.asset.clone(),
            amount,
        };
        Ok(Operation {
            source_account: source,
            body: OperationBody::Payment(payment),
        })
    }
    /// Send a native or issued asset to a G or M destination.
    pub async fn transfer(
        &self,
        to: impl Into<MuxedAccount>,
        amount: impl ClassicAmount,
        params: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        let operation = self.transfer_operation(to, amount, None)?;
        self.submit(operation.body, params.into()).await
    }
    /// Issue credit with the asset issuer as operation source.
    pub async fn mint(
        &self,
        to: impl Into<MuxedAccount>,
        amount: impl ClassicAmount,
        config: TransactionConfig,
    ) -> Result<ClassicOutcome> {
        let source = self.require_issuer(STAS_019)?;
        self.transfer(to, amount, config.operation_source(source))
            .await
    }
    /// Return credit to the issuing account, reducing outstanding supply.
    pub async fn burn(
        &self,
        amount: impl ClassicAmount,
        params: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        let issuer = self.require_issuer(STAS_020)?;
        self.transfer(issuer, amount, params).await
    }
    /// Submit a set-trustline-flags operation as the issuer or selected operation source.
    pub async fn set_trust_line_flags(
        &self,
        trustor: &AccountId,
        flags: TrustlineFlags,
        params: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        let params = params.into().default_issuer(self, STAS_007)?;
        let (set_flags, clear_flags) = flags.masks()?;
        let op = SetTrustLineFlagsOp {
            trustor: trustor.clone(),
            asset: self.asset.clone(),
            set_flags,
            clear_flags,
        };
        self.submit(OperationBody::SetTrustLineFlags(op), params)
            .await
    }
    /// Grant ordinary transfer permission or revoke it while preserving existing
    /// liability permission.
    pub async fn set_authorized(
        &self,
        id: &AccountId,
        authorize: bool,
        config: TransactionConfig,
    ) -> Result<ClassicOutcome> {
        if self.is_native() {
            return Err(STAS_021.failure());
        }
        let maintain = if authorize {
            false
        } else {
            let flags = self
                .get_trustline(id)
                .await?
                .ok_or_else(|| STAS_022.failure())?
                .flags();
            flags.authorized || flags.authorized_to_maintain_liabilities
        };
        let flags = TrustlineFlags {
            authorized: Some(authorize),
            maintain_liabilities: Some(maintain),
            clawback_enabled: None,
        };
        self.set_trust_line_flags(id, flags, config).await
    }
    /// Submit an issuer clawback of a positive amount from a holder.
    pub async fn clawback(
        &self,
        from: impl Into<MuxedAccount>,
        amount: impl ClassicAmount,
        params: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        let params = params.into().default_issuer(self, STAS_009)?;
        let amount = units(amount, false, STAS_010)?;
        let op = ClawbackOp {
            asset: self.asset.clone(),
            from: from.into(),
            amount,
        };
        self.submit(OperationBody::Clawback(op), params).await
    }
    /// Create a claimable balance for the supplied claimant predicates.
    pub async fn create_claimable_balance(
        &self,
        amount: impl ClassicAmount,
        claimants: Vec<Claimant>,
        params: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        let amount = units(amount, false, STAS_023)?;
        let op = CreateClaimableBalanceOp {
            asset: self.asset.clone(),
            amount,
            claimants: checked_claimants(claimants)?,
        };
        self.submit(OperationBody::CreateClaimableBalance(op), params.into())
            .await
    }
}
fn checked_claimants(claimants: Vec<Claimant>) -> Result<VecM<Claimant, 10>> {
    if claimants.is_empty() {
        return Err(STAS_023.failure());
    }
    for Claimant::ClaimantTypeV0(c) in &claimants {
        claimable_balance::validate_predicate(&c.predicate).map_err(|e| STAS_023.caused_by(e))?;
    }
    claimants.try_into().map_err(|e| STAS_023.caused_by(e))
}
