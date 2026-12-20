use super::*;

/// Constant-product swap fee in basis points.
pub const CONSTANT_PRODUCT_FEE: i32 = 30;

/// Bounds are expressed in units of A per B, exactly as the deposit operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoolPriceBounds {
    /// Lowest permitted A-per-B reserve ratio.
    pub min_price: StellarPrice,
    /// Highest permitted A-per-B reserve ratio.
    pub max_price: StellarPrice,
}
impl PoolPriceBounds {
    /// Check two exact, positive prices and their ordering.
    pub fn new(minimum: impl PriceInput, maximum: impl PriceInput) -> Result<Self> {
        Self::check(minimum.price(), maximum.price())
    }
    fn check(low: Result<StellarPrice>, high: Result<StellarPrice>) -> Result<Self> {
        let min_price = low?;
        let max_price = high?;
        if min_price > max_price {
            return Err(NLP_012.failure());
        }
        Ok(Self {
            min_price,
            max_price,
        })
    }
    /// Take reciprocals and exchange endpoints to preserve increasing order.
    pub fn invert(self) -> Self {
        let ((a, b), (c, d)) =
            kernel::reciprocal_interval(self.min_price.ratio(), self.max_price.ratio());
        Self {
            min_price: StellarPrice::new(a, b).expect("positive reciprocal"),
            max_price: StellarPrice::new(c, d).expect("positive reciprocal"),
        }
    }
}
/// Exact ownership fraction expressed in integer pool-share units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ownership {
    /// Pool shares held by this account.
    pub shares: i64,
    /// All outstanding shares at the same observation.
    pub total_shares: i64,
}
/// Pool state and a holder’s position from a single batch read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoolPosition {
    /// Pool reserves and supply.
    pub pool: Entry<LiquidityPoolEntry>,
    /// Holder’s share balance and trustline settings.
    pub trustline: Entry<TrustLineEntry>,
    /// Exact share fraction or `None` for a zero-supply pool.
    pub ownership: Option<Ownership>,
    /// RPC ledger shared by both readings.
    pub observed_at_ledger: u32,
}
impl Entry<LiquidityPoolEntry> {
    /// Borrow the pool’s parameters, reserves and share supply.
    pub fn constant_product(&self) -> &LiquidityPoolEntryConstantProduct {
        let LiquidityPoolEntryBody::LiquidityPoolConstantProduct(body) = &self.body;
        body
    }
}
/// Constant-product pool with assets in protocol order and a deterministic ID.
#[derive(Clone)]
pub struct NativeLiquidityPool {
    params: LiquidityPoolConstantProductParameters,
    id: PoolId,
    /// Classic pipeline for changes to this pool or its share trustline.
    pub transaction_pipe: ClassicTransactionPipeline,
}
impl Client {
    /// Construct the canonical pool for two distinct assets.
    pub fn liquidity_pool(&self, first: Asset, second: Asset) -> Result<NativeLiquidityPool> {
        NativeLiquidityPool::new(self.clone(), first, second)
    }
}
/// A labelled amount lets callers use either order without changing the bound pair.
pub type PoolAssetAmount<'a> = (&'a Asset, &'a str);
impl NativeLiquidityPool {
    /// Sort the asset pair, encode its parameters and derive the pool ID.
    pub fn new(client: Client, first: Asset, second: Asset) -> Result<Self> {
        use std::cmp::Ordering;
        let (asset_a, asset_b) = match first.cmp(&second) {
            Ordering::Less => (first, second),
            Ordering::Greater => (second, first),
            Ordering::Equal => return Err(NLP_001.failure()),
        };
        let params = LiquidityPoolConstantProductParameters {
            asset_a,
            asset_b,
            fee: CONSTANT_PRODUCT_FEE,
        };
        let bytes = wire::encode(&LiquidityPoolParameters::LiquidityPoolConstantProduct(
            params.clone(),
        ));
        bytes.map(|bytes| Self {
            id: PoolId(Hash(hash(bytes))),
            params,
            transaction_pipe: client.classic_pipeline(),
        })
    }
    /// Initialize a network client and its canonical pool.
    pub fn from_network(network: NetworkConfig, a: Asset, b: Asset) -> Result<Self> {
        let client = Client::new(network).map_err(|e| NLP_002.caused_by(e))?;
        Self::new(client, a, b)
    }
    /// Add a plugin to the pool’s classic transaction pipeline.
    #[must_use]
    pub fn with_plugin(mut self, plugin: impl TransactionPlugin + 'static) -> Self {
        self.transaction_pipe = self.transaction_pipe.with_plugin(plugin);
        self
    }
    /// Borrow the pool identifier derived from the canonical parameters.
    pub fn pool_id(&self) -> &PoolId {
        &self.id
    }
    /// First asset in protocol order, independent of constructor order.
    pub fn asset_a(&self) -> &Asset {
        &self.params.asset_a
    }
    /// Second asset in protocol order.
    pub fn asset_b(&self) -> &Asset {
        &self.params.asset_b
    }
    /// Change-trust representation containing the complete pool parameters.
    pub fn pool_share_asset(&self) -> ChangeTrustAsset {
        ChangeTrustAsset::PoolShare(LiquidityPoolParameters::LiquidityPoolConstantProduct(
            self.params.clone(),
        ))
    }
    /// Trustline entry identifier containing the pool ID.
    pub fn trustline_asset(&self) -> TrustLineAsset {
        TrustLineAsset::PoolShare(self.id.clone())
    }
    /// Convert caller-specified quote-per-base bounds to A per B, inverting both
    /// endpoints when needed.
    pub fn price_bounds(
        &self,
        base: &Asset,
        quote: &Asset,
        minimum: impl PriceInput,
        maximum: impl PriceInput,
    ) -> Result<PoolPriceBounds> {
        self.bounds(base, quote, minimum.price(), maximum.price())
    }
    fn bounds(
        &self,
        base: &Asset,
        quote: &Asset,
        low: Result<StellarPrice>,
        high: Result<StellarPrice>,
    ) -> Result<PoolPriceBounds> {
        if base == self.asset_b() && quote == self.asset_a() {
            return PoolPriceBounds::check(low, high);
        }
        if base == self.asset_a() && quote == self.asset_b() {
            return PoolPriceBounds::check(low, high).map(PoolPriceBounds::invert);
        }
        Err(NLP_011.failure())
    }
    /// Require the pool’s current ledger entry.
    pub async fn get_state(&self) -> Result<Entry<LiquidityPoolEntry>> {
        self.transaction_pipe
            .client()
            .ledger_entries()
            .get(keys::liquidity_pool(&self.id))
            .await
            .map_err(|e| NLP_006.caused_by(e))?
            .ok_or_else(|| NLP_007.failure())
    }
    /// Require an account’s share trustline for this pool.
    pub async fn get_trustline(&self, id: &AccountId) -> Result<Entry<TrustLineEntry>> {
        self.transaction_pipe
            .client()
            .ledger_entries()
            .trustline(id, self.trustline_asset())
            .await
            .map_err(|e| transport(e, NLP_010))
    }
    /// Both values are decoded from a single RPC response at one observed ledger.
    pub async fn get_position(&self, account: &AccountId) -> Result<PoolPosition> {
        let keys = [
            keys::liquidity_pool(&self.id).into(),
            keys::trustline(account, self.trustline_asset()).into(),
        ];
        let response = self
            .transaction_pipe
            .client()
            .ledger_entries()
            .query_many(&keys)
            .await
            .map_err(|e| transport(e, NLP_015))?;
        let mut entries = response.entries.into_iter();
        let pool = entries
            .next()
            .flatten()
            .ok_or_else(|| NLP_013.failure())
            .and_then(|v| v.try_map(LedgerKeyLiquidityPool::extract))?;
        let trustline = entries
            .next()
            .flatten()
            .ok_or_else(|| NLP_014.failure())
            .and_then(|v| v.try_map(LedgerKeyTrustLine::extract))?;
        let total_shares = pool.constant_product().total_pool_shares;
        let ownership = (total_shares != 0).then_some(Ownership {
            shares: trustline.balance,
            total_shares,
        });
        Ok(PoolPosition {
            pool,
            trustline,
            ownership,
            observed_at_ledger: response.latest_ledger,
        })
    }
    /// Construct a pool-share trustline operation with the requested limit.
    pub fn change_trust_operation(
        &self,
        limit: impl ClassicAmount,
        source: Option<MuxedAccount>,
    ) -> Result<Operation> {
        asset::units(limit, true, NLP_003).map(|limit| Operation {
            source_account: source,
            body: OperationBody::ChangeTrust(ChangeTrustOp {
                line: self.pool_share_asset(),
                limit,
            }),
        })
    }
    /// Construct a deposit with maximum inputs in canonical A and B order.
    pub fn deposit_operation(
        &self,
        maximum_a: impl ClassicAmount,
        maximum_b: impl ClassicAmount,
        bounds: PoolPriceBounds,
        source: Option<MuxedAccount>,
    ) -> Result<Operation> {
        self.deposit_limits(
            asset::units(maximum_a, false, NLP_004),
            asset::units(maximum_b, false, NLP_004),
            bounds,
            source,
        )
    }
    fn deposit_limits(
        &self,
        a: Result<i64>,
        b: Result<i64>,
        bounds: PoolPriceBounds,
        source: Option<MuxedAccount>,
    ) -> Result<Operation> {
        if bounds.min_price > bounds.max_price {
            return Err(NLP_012.failure());
        }
        let deposit = LiquidityPoolDepositOp {
            liquidity_pool_id: self.id.clone(),
            max_amount_a: a?,
            max_amount_b: b?,
            min_price: bounds.min_price.into(),
            max_price: bounds.max_price.into(),
        };
        Ok(Operation {
            source_account: source,
            body: OperationBody::LiquidityPoolDeposit(deposit),
        })
    }
    /// Construct a share withdrawal with minimum outputs in A and B order.
    pub fn withdraw_operation(
        &self,
        amount: impl ClassicAmount,
        minimum_a: impl ClassicAmount,
        minimum_b: impl ClassicAmount,
        source: Option<MuxedAccount>,
    ) -> Result<Operation> {
        let limits = [
            asset::units(amount, false, NLP_005),
            asset::units(minimum_a, true, NLP_005),
            asset::units(minimum_b, true, NLP_005),
        ];
        self.withdraw_limits(limits, source)
    }
    fn withdraw_limits(
        &self,
        [amount, a, b]: [Result<i64>; 3],
        source: Option<MuxedAccount>,
    ) -> Result<Operation> {
        let withdraw = LiquidityPoolWithdrawOp {
            liquidity_pool_id: self.id.clone(),
            amount: amount?,
            min_amount_a: a?,
            min_amount_b: b?,
        };
        Ok(Operation {
            source_account: source,
            body: OperationBody::LiquidityPoolWithdraw(withdraw),
        })
    }
    async fn submit(&self, op: Result<Operation>, tx: ClassicInvocation) -> Result<ClassicOutcome> {
        let mut op = op?;
        op.source_account = Some(tx.source().clone());
        self.transaction_pipe.run(tx.config.operation(op)).await
    }
    /// Submit a change to the holder’s pool-share trustline.
    pub async fn change_trust(
        &self,
        limit: impl ClassicAmount,
        tx: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        self.submit(self.change_trust_operation(limit, None), tx.into())
            .await
    }
    /// Deposit up to the two input limits within the allowed price interval.
    pub async fn deposit(
        &self,
        maximum_a: impl ClassicAmount,
        maximum_b: impl ClassicAmount,
        bounds: PoolPriceBounds,
        tx: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        self.submit(
            self.deposit_operation(maximum_a, maximum_b, bounds, None),
            tx.into(),
        )
        .await
    }
    /// Redeem shares subject to minimum amounts of each underlying asset.
    pub async fn withdraw(
        &self,
        amount: impl ClassicAmount,
        minimum_a: impl ClassicAmount,
        minimum_b: impl ClassicAmount,
        tx: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        self.submit(
            self.withdraw_operation(amount, minimum_a, minimum_b, None),
            tx.into(),
        )
        .await
    }
    fn ordered<'a>(
        &self,
        values: &[PoolAssetAmount<'a>],
        code: ErrorCode,
    ) -> Result<(&'a str, &'a str)> {
        match values {
            [(a, x), (b, y)] if *a == self.asset_a() && *b == self.asset_b() => Ok((x, y)),
            [(b, y), (a, x)] if *a == self.asset_a() && *b == self.asset_b() => Ok((x, y)),
            _ => Err(code.failure()),
        }
    }
    /// Deposit amounts keyed by asset so caller order is immaterial.
    pub async fn deposit_by_asset(
        &self,
        maximum: &[PoolAssetAmount<'_>],
        bounds: PoolPriceBounds,
        tx: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        let (a, b) = self.ordered(maximum, NLP_008)?;
        self.deposit(a, b, bounds, tx).await
    }
    /// Redeem shares with minimum outputs keyed by asset.
    pub async fn withdraw_by_asset(
        &self,
        amount: impl ClassicAmount,
        minimum: &[PoolAssetAmount<'_>],
        tx: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        let (a, b) = self.ordered(minimum, NLP_009)?;
        self.withdraw(amount, a, b, tx).await
    }
}
