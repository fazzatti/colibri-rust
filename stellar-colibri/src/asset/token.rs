use super::*;
/// Pass a normal transaction configuration or supply pre-existing Soroban
/// authorizations (for example, from an interactive wallet) as well.
#[derive(Clone)]
pub struct TokenInvocation {
    /// Signers, resource settings and submission options.
    pub config: TransactionConfig,
    /// Preexisting authorization entries for the host function.
    pub auth: VecM<SorobanAuthorizationEntry>,
}
impl From<TransactionConfig> for TokenInvocation {
    fn from(config: TransactionConfig) -> Self {
        Self {
            config,
            auth: VecM::default(),
        }
    }
}
impl TransactionConfig {
    /// Include explicit authorization entries on a token invocation.
    pub fn with_authorizations(self, auth: VecM<SorobanAuthorizationEntry>) -> TokenInvocation {
        TokenInvocation { config: self, auth }
    }
}
/// Standard SEP-41 method identifiers with their original contract names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenMethod {
    /// Query a spender’s remaining allowance.
    Allowance,
    /// Set an allowance and its expiration.
    Approve,
    /// Read an account or contract balance.
    Balance,
    /// Transfer as the owner.
    Transfer,
    /// Transfer as an approved spender.
    TransferFrom,
    /// Burn the owner’s units.
    Burn,
    /// Burn as an approved spender.
    BurnFrom,
    /// Read the decimal scale.
    Decimals,
    /// Read the descriptive token name.
    Name,
    /// Read the token symbol.
    Symbol,
}
#[derive(Clone, Copy)]
enum TokenType {
    Address,
    Destination,
    Amount,
    Ledger,
}
impl TokenType {
    const fn stellar_type(self) -> &'static str {
        match self {
            Self::Address | Self::Destination => "address",
            Self::Amount => "i128",
            Self::Ledger => "u32",
        }
    }
    fn accepts(self, value: &ScVal) -> bool {
        match self {
            Self::Address => values::address_value(value, false).is_ok(),
            Self::Destination => values::address_value(value, true).is_ok(),
            Self::Amount => matches!(value, ScVal::I128(_)),
            Self::Ledger => matches!(value, ScVal::U32(_)),
        }
    }
}
impl TokenMethod {
    /// Exact SEP-41 function symbol used in XDR.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Allowance => "allowance",
            Self::Approve => "approve",
            Self::Balance => "balance",
            Self::Transfer => "transfer",
            Self::TransferFrom => "transfer_from",
            Self::Burn => "burn",
            Self::BurnFrom => "burn_from",
            Self::Decimals => "decimals",
            Self::Name => "name",
            Self::Symbol => "symbol",
        }
    }
    fn parameters(self) -> &'static [(TokenType, &'static str, ErrorCode)] {
        use TokenType::*;
        match self {
            Self::Allowance => &[
                (Address, "from", SEP41_TOKEN_002),
                (Address, "spender", SEP41_TOKEN_003),
            ],
            Self::Approve => &[
                (Address, "from", SEP41_TOKEN_004),
                (Address, "spender", SEP41_TOKEN_005),
                (Amount, "amount", SEP41_TOKEN_006),
                (Ledger, "liveUntilLedger", SEP41_TOKEN_007),
            ],
            Self::Balance => &[(Address, "id", SEP41_TOKEN_008)],
            Self::Transfer => &[
                (Address, "from", SEP41_TOKEN_009),
                (Destination, "to", SEP41_TOKEN_010),
                (Amount, "amount", SEP41_TOKEN_011),
            ],
            Self::TransferFrom => &[
                (Address, "spender", SEP41_TOKEN_012),
                (Address, "from", SEP41_TOKEN_013),
                (Address, "to", SEP41_TOKEN_014),
                (Amount, "amount", SEP41_TOKEN_015),
            ],
            Self::Burn => &[
                (Address, "from", SEP41_TOKEN_016),
                (Amount, "amount", SEP41_TOKEN_017),
            ],
            Self::BurnFrom => &[
                (Address, "spender", SEP41_TOKEN_018),
                (Address, "from", SEP41_TOKEN_019),
                (Amount, "amount", SEP41_TOKEN_020),
            ],
            Self::Decimals | Self::Name | Self::Symbol => &[],
        }
    }
    /// Validate a raw call before submitting or signing, including each argument's error code.
    pub fn call(self, id: &ContractId, args: Vec<ScVal>) -> Result<ContractCall> {
        let params = self.parameters();
        if args.len() != params.len() {
            return Err(values::schema_error(format!(
                "{} expects {} arguments",
                self.name(),
                params.len()
            )));
        }
        for (arg, (kind, argument, code)) in args.iter().zip(params) {
            if !kind.accepts(arg) {
                let name = self.name();
                let ty = kind.stellar_type();
                let cause = values::schema_error(format!(
                    "Expected {ty}, received {}",
                    values::type_name(arg)
                ));
                return Err(code.error(format!("Failed to encode SEP-41 {name} argument"))
                     .with_details(format!("The '{argument}' argument for SEP-41 '{name}' could not be encoded as '{ty}'. See the cause for more details."))
                     .with_data(json!({"functionName":name,"argumentName":argument,"stellarType":ty,"value":arg}))
                     .with_cause(cause));
            }
        }
        ContractCall::new(id.clone(), self.name(), args)
    }
}
#[derive(Clone, Default)]
struct Descriptions {
    name: Memoize<(), String>,
    symbol: Memoize<(), String>,
    decimals: Memoize<(), u32>,
}
/// An unprivileged token interface. Use `contract` for extensions and for
/// customizing either pipeline. The cache is restricted to descriptive reads.
#[derive(Clone)]
pub struct Sep41TokenContract {
    contract: Contract,
    id: ContractId,
    description: Descriptions,
    missing: ErrorCode,
}
fn addr(a: &ScAddress) -> ScVal {
    ScVal::Address(a.clone())
}
impl Sep41TokenContract {
    /// Bind the standard methods to an address without loading a contract spec.
    pub fn new(client: Client, id: ContractId) -> Self {
        Self {
            contract: client.contract(id.clone()),
            id,
            description: Descriptions::default(),
            missing: SEP41_TOKEN_001,
        }
    }
    pub(super) fn sac(client: Client, id: ContractId) -> Self {
        Self {
            missing: SAC_004,
            ..Self::new(client, id)
        }
    }
    /// Access the underlying contract for nonstandard methods and inspection.
    pub fn contract(&self) -> &Contract {
        &self.contract
    }
    /// Borrow the deployed token address.
    pub fn id(&self) -> &ContractId {
        &self.id
    }
    /// Replace the name, symbol and precision caches with the supplied policy.
    #[must_use]
    pub fn with_cache(mut self, policy: MemoizePolicy) -> Self {
        self.description = Descriptions {
            name: Memoize::new(policy),
            symbol: Memoize::new(policy),
            decimals: Memoize::new(policy),
        };
        self
    }
    /// Invalidate all three cached token description fields.
    pub async fn clear_cache(&self) {
        self.description.decimals.clear().await;
        self.description.name.clear().await;
        self.description.symbol.clear().await;
    }
    /// Customize the simulation-only pipeline.
    pub fn read_pipe(&mut self) -> &mut crate::ReadFromContractPipeline {
        &mut self.contract.read_pipe
    }
    /// Customize the signed invocation pipeline.
    pub fn invoke_pipe(&mut self) -> &mut crate::InvokeContractPipeline {
        &mut self.contract.invoke_pipe
    }
    pub(super) async fn read<T: SorobanValue>(&self, method: &str, args: Vec<ScVal>) -> Result<T> {
        let result = self.contract.read_raw(method, args).await;
        decode_token_value(result, method, self.missing)
    }
    pub(super) async fn submit(
        &self,
        call: Result<ContractCall>,
        params: TokenInvocation,
    ) -> Result<Submission> {
        let mut call = call?;
        call.auth = params.auth;
        call.invoke(&self.contract.invoke_pipe, params.config).await
    }
    /// Low-level access to every standard method, including the XDR arguments.
    pub fn call(&self, method: TokenMethod, args: Vec<ScVal>) -> Result<ContractCall> {
        method.call(&self.id, args)
    }
    /// Read the token’s descriptive name using the configured cache policy.
    pub async fn name(&self) -> Result<String> {
        self.description
            .name
            .get((), || self.read("name", vec![]))
            .await
    }
    /// Read the token symbol using the configured cache policy.
    pub async fn symbol(&self) -> Result<String> {
        self.description
            .symbol
            .get((), || self.read("symbol", vec![]))
            .await
    }
    /// Read the number of decimal places used to display integer balances.
    pub async fn decimals(&self) -> Result<u32> {
        self.description
            .decimals
            .get((), || self.read("decimals", vec![]))
            .await
    }
    /// Simulate the remaining amount a spender may use for an owner.
    pub async fn allowance(&self, from: &ScAddress, spender: &ScAddress) -> Result<i128> {
        let call = self.call(TokenMethod::Allowance, vec![addr(from), addr(spender)])?;
        let result = call.read(&self.contract.read_pipe).await;
        decode_token_value(result, "allowance", self.missing)
    }
    /// Read the balance in integer units without caching it.
    pub async fn balance(&self, id: &ScAddress) -> Result<i128> {
        let call = self.call(TokenMethod::Balance, vec![addr(id)])?;
        let result = call.read(&self.contract.read_pipe).await;
        decode_token_value(result, "balance", self.missing)
    }
    /// Set an allowance in integer units with an absolute expiration ledger.
    pub async fn approve(
        &self,
        from: &ScAddress,
        spender: &ScAddress,
        amount: i128,
        live_until_ledger: u32,
        params: impl Into<TokenInvocation>,
    ) -> Result<Submission> {
        let call = self.call(
            TokenMethod::Approve,
            vec![
                addr(from),
                addr(spender),
                amount.into(),
                ScVal::U32(live_until_ledger),
            ],
        );
        self.submit(call, params.into()).await
    }
    /// Transfer integer units directly between addresses.
    pub async fn transfer(
        &self,
        from: &ScAddress,
        to: &ScAddress,
        amount: i128,
        params: impl Into<TokenInvocation>,
    ) -> Result<Submission> {
        let call = self.call(
            TokenMethod::Transfer,
            vec![addr(from), addr(to), amount.into()],
        );
        self.submit(call, params.into()).await
    }
    /// Use a spender’s allowance to transfer the owner’s units.
    pub async fn transfer_from(
        &self,
        spender: &ScAddress,
        from: &ScAddress,
        to: &ScAddress,
        amount: i128,
        params: impl Into<TokenInvocation>,
    ) -> Result<Submission> {
        let call = self.call(
            TokenMethod::TransferFrom,
            vec![addr(spender), addr(from), addr(to), amount.into()],
        );
        self.submit(call, params.into()).await
    }
    /// Burn integer units from the given owner.
    pub async fn burn(
        &self,
        from: &ScAddress,
        amount: i128,
        params: impl Into<TokenInvocation>,
    ) -> Result<Submission> {
        let call = self.call(TokenMethod::Burn, vec![addr(from), amount.into()]);
        self.submit(call, params.into()).await
    }
    /// Use the spender’s allowance to burn the owner’s units.
    pub async fn burn_from(
        &self,
        spender: &ScAddress,
        from: &ScAddress,
        amount: i128,
        params: impl Into<TokenInvocation>,
    ) -> Result<Submission> {
        let call = self.call(
            TokenMethod::BurnFrom,
            vec![addr(spender), addr(from), amount.into()],
        );
        self.submit(call, params.into()).await
    }
}
/// Decode a typed token return value and specialize missing-result errors for the
/// requested interface.
pub fn decode_token_value<T: SorobanValue>(
    result: Result<ScVal>,
    method: &str,
    missing: ErrorCode,
) -> Result<T> {
    match result {
        Err(e) if e.is(PIPE_SIMTRV_001) => {
            let details = if missing == SEP41_TOKEN_001 {
                format!("The SEP-41 method '{method}' completed without its required return value.")
            } else {
                format!(
                    "The expected return value from the contract method '{method}' was not found."
                )
            };
            Err(missing
                .data(json!({"functionName":method}))
                .with_details(details)
                .with_cause(e))
        }
        Err(e) => Err(e),
        Ok(v) => T::from_scval(&v),
    }
}
