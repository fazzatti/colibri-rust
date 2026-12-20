use super::*;
/// The decentralized exchange reuses a classic pipeline. The operation
/// source is pinned before a plugin can select a channel for the envelope.
#[derive(Clone)]
pub struct Sdex {
    /// Pipeline used for submitting exchange operations.
    pub transaction_pipe: ClassicTransactionPipeline,
}
pub use self::Sdex as SDEX;
impl Client {
    /// Create an exchange client sharing this network and RPC transport.
    pub fn sdex(&self) -> Sdex {
        Sdex::new(self.clone())
    }
}
/// For inputs from JavaScript or JSON applications using binary64. Use an
/// i64 or `keys::parse_offer_id` for full-width native IDs.
pub fn offer_id_from_number(n: f64) -> Result<i64> {
    if n.abs() > 9_007_199_254_740_991.0 || n.fract() != 0.0 {
        return Err(SDEX_009.failure());
    }
    Ok(n as i64)
}
#[derive(Clone, Copy)]
enum Action {
    Sell,
    Buy,
    Passive,
    UpdateSell(i64),
    UpdateBuy(i64),
}
impl Action {
    fn validate(self) -> Result<ErrorCode> {
        match self {
            Self::Sell => Ok(SDEX_001),
            Self::UpdateSell(id) if id <= 0 => Err(SDEX_007.failure()),
            Self::UpdateSell(_) => Ok(SDEX_002),
            Self::Buy => Ok(SDEX_003),
            Self::UpdateBuy(id) if id <= 0 => Err(SDEX_008.failure()),
            Self::UpdateBuy(_) => Ok(SDEX_004),
            Self::Passive => Ok(SDEX_005),
        }
    }
    fn operation(self, selling: Asset, buying: Asset, amount: i64, price: Price) -> OperationBody {
        match self {
            Self::Sell | Self::UpdateSell(_) => {
                let offer_id = if let Self::UpdateSell(id) = self {
                    id
                } else {
                    0
                };
                OperationBody::ManageSellOffer(ManageSellOfferOp {
                    selling,
                    buying,
                    amount,
                    price,
                    offer_id,
                })
            }
            Self::Buy | Self::UpdateBuy(_) => {
                let offer_id = if let Self::UpdateBuy(id) = self {
                    id
                } else {
                    0
                };
                OperationBody::ManageBuyOffer(ManageBuyOfferOp {
                    selling,
                    buying,
                    buy_amount: amount,
                    price,
                    offer_id,
                })
            }
            Self::Passive => OperationBody::CreatePassiveSellOffer(CreatePassiveSellOfferOp {
                selling,
                buying,
                amount,
                price,
            }),
        }
    }
}
struct Order {
    selling: Asset,
    buying: Asset,
    amount: Result<Amount>,
    price: Result<StellarPrice>,
}
impl Order {
    fn new(
        selling: Asset,
        buying: Asset,
        amount: impl ClassicAmount,
        price: impl PriceInput,
    ) -> Self {
        Self {
            selling,
            buying,
            amount: amount.amount(),
            price: price.price(),
        }
    }
    fn operation(self, action: Action) -> Result<OperationBody> {
        let code = action.validate()?;
        let price = self.price?;
        let amount = self.amount.map_err(|e| code.caused_by(e))?;
        if self.selling == self.buying {
            return Err(code.error("Selling and buying assets must differ"));
        }
        Ok(action.operation(self.selling, self.buying, amount.stroops(), price.into()))
    }
}
impl Sdex {
    /// Bind order management to an existing client.
    pub fn new(client: Client) -> Self {
        Self {
            transaction_pipe: client.classic_pipeline(),
        }
    }
    /// Add a hook to the exchange’s classic transaction pipeline.
    #[must_use]
    pub fn with_plugin(mut self, p: impl TransactionPlugin + 'static) -> Self {
        self.transaction_pipe = self.transaction_pipe.with_plugin(p);
        self
    }
    /// Read an optional offer by its seller and ID.
    pub async fn get_offer(
        &self,
        seller: &AccountId,
        offer_id: i64,
    ) -> Result<Option<Entry<OfferEntry>>> {
        let key = keys::offer(seller, offer_id)?;
        self.transaction_pipe
            .client()
            .ledger_entries()
            .get(key)
            .await
            .map_err(|e| transport(e, SDEX_010))
    }
    async fn submit(
        &self,
        order: Order,
        action: Action,
        input: ClassicInvocation,
    ) -> Result<ClassicOutcome> {
        let op = order.operation(action)?;
        self.transaction_pipe.run(input.operation(op)).await
    }
    /// Sell a specified amount at a minimum price in buying units per selling unit.
    pub async fn create_sell_offer(
        &self,
        selling: Asset,
        buying: Asset,
        amount: impl ClassicAmount,
        price: impl PriceInput,
        tx: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        self.submit(
            Order::new(selling, buying, amount, price),
            Action::Sell,
            tx.into(),
        )
        .await
    }
    /// Replace a sell offer by ID using the native manage-sell operation.
    pub async fn update_sell_offer(
        &self,
        id: i64,
        selling: Asset,
        buying: Asset,
        amount: impl ClassicAmount,
        price: impl PriceInput,
        tx: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        self.submit(
            Order::new(selling, buying, amount, price),
            Action::UpdateSell(id),
            tx.into(),
        )
        .await
    }
    /// Buy a specified amount at a maximum price in selling units per buying unit.
    pub async fn create_buy_offer(
        &self,
        selling: Asset,
        buying: Asset,
        buy_amount: impl ClassicAmount,
        price: impl PriceInput,
        tx: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        self.submit(
            Order::new(selling, buying, buy_amount, price),
            Action::Buy,
            tx.into(),
        )
        .await
    }
    /// Replace a buy offer by ID using the native manage-buy operation.
    pub async fn update_buy_offer(
        &self,
        id: i64,
        selling: Asset,
        buying: Asset,
        buy_amount: impl ClassicAmount,
        price: impl PriceInput,
        tx: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        self.submit(
            Order::new(selling, buying, buy_amount, price),
            Action::UpdateBuy(id),
            tx.into(),
        )
        .await
    }
    /// Submit a passive offer that avoids matching existing offers at exactly its price.
    pub async fn create_passive_sell_offer(
        &self,
        selling: Asset,
        buying: Asset,
        amount: impl ClassicAmount,
        price: impl PriceInput,
        tx: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        self.submit(
            Order::new(selling, buying, amount, price),
            Action::Passive,
            tx.into(),
        )
        .await
    }
    /// Read the existing offer and submit a zero-amount update with the seller as source.
    pub async fn cancel_offer(
        &self,
        seller: &AccountId,
        id: i64,
        config: TransactionConfig,
    ) -> Result<ClassicOutcome> {
        let offer = self
            .get_offer(seller, id)
            .await?
            .ok_or_else(|| {
                SDEX_006.data(json!({"seller":seller.to_string(),"offerId":id.to_string()}))
            })?
            .value;
        self.update_sell_offer(
            offer.offer_id,
            offer.selling,
            offer.buying,
            Amount::ZERO,
            offer.price,
            config.operation_source(seller.clone()),
        )
        .await
    }
    /// Sell `amount` of `asset` with a minimum receive-per-unit price.
    pub async fn sell(
        &self,
        asset: Asset,
        amount: impl ClassicAmount,
        receive: Asset,
        minimum_receive_per_unit: impl PriceInput,
        tx: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        self.create_sell_offer(asset, receive, amount, minimum_receive_per_unit, tx)
            .await
    }
    /// Buy `amount` of `asset` with a maximum spend-per-unit price.
    pub async fn buy(
        &self,
        asset: Asset,
        amount: impl ClassicAmount,
        pay_with: Asset,
        maximum_spend_per_unit: impl PriceInput,
        tx: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        self.create_buy_offer(pay_with, asset, amount, maximum_spend_per_unit, tx)
            .await
    }
    /// Update a sale using the asset sold, amount and minimum receive-per-unit price.
    pub async fn update_sell(
        &self,
        id: i64,
        asset: Asset,
        amount: impl ClassicAmount,
        receive: Asset,
        minimum_receive_per_unit: impl PriceInput,
        tx: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        self.update_sell_offer(id, asset, receive, amount, minimum_receive_per_unit, tx)
            .await
    }
    /// Update a purchase using the asset bought, amount and maximum spend-per-unit price.
    pub async fn update_buy(
        &self,
        id: i64,
        asset: Asset,
        amount: impl ClassicAmount,
        pay_with: Asset,
        maximum_spend_per_unit: impl PriceInput,
        tx: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        self.update_buy_offer(id, pay_with, asset, amount, maximum_spend_per_unit, tx)
            .await
    }
    /// Sell passively using an explicit minimum receive-per-unit price.
    pub async fn passive_sell(
        &self,
        asset: Asset,
        amount: impl ClassicAmount,
        receive: Asset,
        minimum_receive_per_unit: impl PriceInput,
        tx: impl Into<ClassicInvocation>,
    ) -> Result<ClassicOutcome> {
        self.create_passive_sell_offer(asset, receive, amount, minimum_receive_per_unit, tx)
            .await
    }
}
