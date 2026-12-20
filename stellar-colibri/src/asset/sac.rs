use super::*;
use crate::ledger::{Entry, keys};
use std::ops::Deref;

/// Named functions on the built-in Stellar Asset Contract, including
/// SEP-41 functions and its privileged administrative operations.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[repr(u8)]
pub enum SacMethod {
    /// Read token precision.
    Decimals,
    /// Read the canonical asset name.
    Name,
    /// Read the token symbol.
    Symbol,
    /// Inspect a spending allowance.
    Allowance,
    /// Authorize an allowance until a ledger.
    Approve,
    /// Read the balance in integer units.
    Balance,
    /// Check permission to hold or transfer the asset.
    Authorized,
    /// Establish trust for an address.
    Trust,
    /// Move units directly from an owner.
    Transfer,
    /// Spend from an owner’s allowance.
    TransferFrom,
    /// Destroy the caller’s units.
    Burn,
    /// Burn units using an allowance.
    BurnFrom,
    /// Replace the administrator.
    SetAdmin,
    /// Read the administrator.
    Admin,
    /// Change an address’s authorization.
    SetAuthorized,
    /// Issue units to a recipient.
    Mint,
    /// Reclaim units from a holder.
    Clawback,
}

impl SacMethod {
    /// The case-sensitive ABI symbol used for invocation.
    pub const fn name(self) -> &'static str {
        const NAMES: [&str; SacMethod::Clawback as usize + 1] = [
            TokenMethod::Decimals.name(),
            TokenMethod::Name.name(),
            TokenMethod::Symbol.name(),
            TokenMethod::Allowance.name(),
            TokenMethod::Approve.name(),
            TokenMethod::Balance.name(),
            "authorized",
            "trust",
            TokenMethod::Transfer.name(),
            TokenMethod::TransferFrom.name(),
            TokenMethod::Burn.name(),
            TokenMethod::BurnFrom.name(),
            "set_admin",
            "admin",
            "set_authorized",
            "mint",
            "clawback",
        ];
        NAMES[self as usize]
    }
}

/// Standard SEP-41 operations plus the privileged Stellar Asset Contract interface.
#[derive(Clone)]
pub struct StellarAssetContract {
    token: Sep41TokenContract,
    asset: Asset,
}
impl Deref for StellarAssetContract {
    type Target = Sep41TokenContract;
    fn deref(&self) -> &Self::Target {
        &self.token
    }
}
fn metadata(map: &ScMap) -> Option<&ScVal> {
    map.iter().rev().find_map(|item| {
        let key = match &item.key {
            ScVal::Symbol(s) => s.0.as_slice(),
            ScVal::String(s) | ScVal::ExecutableTag(s) => s.0.as_slice(),
            _ => return None,
        };
        (key == b"METADATA").then_some(&item.val)
    })
}
fn metadata_name(storage: Option<&ScMap>) -> Option<serde_json::Value> {
    // Instance storage may mix enum and text keys. METADATA itself must
    // decode to a record, with every key representable as text.
    let entry = values::parse_scval(metadata(storage?)?);
    entry.get("name").map(values::Parsed::to_json)
}
/// Require a Stellar Asset executable and parse its canonical name from instance storage.
pub fn asset_from_instance(instance: &ScContractInstance) -> Result<Asset> {
    resolve_asset(instance, None)
}

fn resolve_asset(instance: &ScContractInstance, id: Option<&ContractId>) -> Result<Asset> {
    if instance.executable != ContractExecutable::StellarAsset {
        let executable = if matches!(&instance.executable, ContractExecutable::Wasm(_)) {
            "wasm"
        } else {
            "externalRef"
        };
        return Err(
            SAC_005.data(json!({"contractId":id.map(ToString::to_string),"executable":executable}))
        );
    }
    let name = metadata_name(instance.storage.as_ref());
    let invalid =
        || SAC_006.data(json!({"contractId":id.map(ToString::to_string),"canonical":name}));
    let text = name
        .as_ref()
        .and_then(serde_json::Value::as_str)
        .ok_or_else(invalid)?;
    parse_canonical(text).map_err(|e| invalid().with_cause(e))
}

fn missing_argument(name: &str) -> crate::ColibriError {
    SAC_001.error(format!("Missing required argument: {name}"))
        .with_details(format!("The argument '{name}' is required to construct a new Contract instance but was not provided."))
        .with_data(json!({"argName":name}))
}
/// Build the host operation for deploying the deterministic asset contract.
pub fn create_stellar_asset_contract(asset: Asset) -> Operation {
    let args = CreateContractArgs {
        executable: ContractExecutable::StellarAsset,
        contract_id_preimage: ContractIdPreimage::Asset(asset),
    };
    Operation {
        source_account: None,
        body: OperationBody::InvokeHostFunction(InvokeHostFunctionOp {
            host_function: HostFunction::CreateContract(args),
            auth: Default::default(),
        }),
    }
}
impl StellarAssetContract {
    /// Derive the native XLM contract on this network.
    pub fn native_xlm(client: Client) -> Result<Self> {
        Self::from_asset(client, Asset::Native)
    }
    /// Derive a contract from an asset code and issuer, using `native` for XLM.
    pub fn new(client: Client, code: &str, issuer: &str) -> Result<Self> {
        if code.is_empty() {
            return Err(missing_argument("code"));
        }
        if issuer.is_empty() {
            return Err(missing_argument("issuer"));
        }
        if issuer == "native" {
            return Self::native_xlm(client);
        }
        let id = issuer.parse().map_err(|e| STAS_001.caused_by(e))?;
        Self::from_asset(client, issued_asset(code, id)?)
    }
    /// Derive a deterministic contract ID from the client’s passphrase and decoded asset.
    pub fn from_asset(client: Client, asset: Asset) -> Result<Self> {
        if client.passphrase().is_empty() {
            return Err(missing_argument("networkPassphrase"));
        }
        asset_contract_id(client.passphrase(), &asset).map(|id| Self {
            token: Sep41TokenContract::sac(client, id),
            asset,
        })
    }
    /// Resolve the asset from the instance, ignoring the mutable administrator.
    /// Verify the network-bound ID before publishing the binding.
    pub async fn from_contract_id(client: Client, id: &ContractId) -> Result<Self> {
        let entry = client.ledger_entries().contract_instance(id).await?;
        let asset = entry.instance().and_then(|v| resolve_asset(v, Some(id)))?;
        Self::from_asset(client, asset).and_then(|s| {
            Self::check_id(id, s.id())?;
            Ok(s)
        })
    }
    fn check_id(expected: &ContractId, found: &ContractId) -> Result<()> {
        if found != expected {
            let expected = expected.to_string();
            let found = found.to_string();
            return Err(SAC_003
                .data(json!({"expected":expected,"found":found}))
                .with_details(format!("The resolved contract ID '{found}' does not match the expected contract ID '{expected}'.")));
        }
        Ok(())
    }
    /// Borrow the associated classic asset.
    pub fn asset(&self) -> &Asset {
        &self.asset
    }
    /// Read its classic code without a contract invocation.
    pub fn code(&self) -> String {
        asset_code(&self.asset)
    }
    /// Account that issued this asset, absent for XLM.
    pub fn issuer(&self) -> Option<&AccountId> {
        asset_issuer(&self.asset)
    }
    /// Whether the contract represents native XLM.
    pub fn is_native_xlm(&self) -> bool {
        matches!(self.asset, Asset::Native)
    }
    /// Ledger key for the contract’s persistent instance data.
    pub fn footprint(&self) -> LedgerKeyContractData {
        keys::contract_instance(self.id())
    }
    /// Require a deployed contract instance and its ledger observation.
    pub async fn instance(&self) -> Result<Entry<ContractDataEntry>> {
        self.contract().instance().await
    }
    /// Replace the cache for descriptive reads such as symbol and decimals.
    #[must_use]
    pub fn with_cache(mut self, policy: MemoizePolicy) -> Self {
        self.token = self.token.with_cache(policy);
        self
    }
    /// Customize the simulation-only pipeline of the underlying token.
    pub fn read_pipe(&mut self) -> &mut crate::ReadFromContractPipeline {
        self.token.read_pipe()
    }
    /// Customize the signed transaction pipeline of the underlying token.
    pub fn invoke_pipe(&mut self) -> &mut crate::InvokeContractPipeline {
        self.token.invoke_pipe()
    }
    /// Idempotent only for an already-existing SAC with the expected ID.
    pub async fn deploy(&self, config: TransactionConfig) -> Result<()> {
        let op = create_stellar_asset_contract(self.asset.clone());
        let result = self.contract().invoke_pipe.run(config.operation(op)).await;
        let id = match result {
            Ok(tx) => tx.contract_id(),
            Err(error) => FailedSimulation::from_error(&error)
                .and_then(|s| s.existing_asset_contract().ok())
                .ok_or(error),
        };
        id.and_then(|id| Self::check_id(self.id(), &id))
            .map_err(|e| {
                SAC_002
                    .data(json!({"asset":{
                        "code":self.code(), "issuer":self.issuer().map(ToString::to_string)
                    }}))
                    .with_cause(e)
            })
    }
    /// Query whether this address is authorized.
    pub async fn authorized(&self, id: &ScAddress) -> Result<bool> {
        self.read(SacMethod::Authorized.name(), vec![id.to_scval()?])
            .await
    }
    /// Read the current contract administrator.
    pub async fn admin(&self) -> Result<ScAddress> {
        self.read(SacMethod::Admin.name(), vec![]).await
    }
    fn admin_call(
        &self,
        method: &str,
        address: &ScAddress,
        value: Option<ScVal>,
    ) -> Result<ContractCall> {
        let mut args = vec![address.to_scval()?];
        args.extend(value);
        self.contract().call(method, args)
    }
    /// Request trust for an address through the contract.
    pub async fn trust(
        &self,
        address: &ScAddress,
        params: impl Into<TokenInvocation>,
    ) -> Result<Submission> {
        self.submit(
            self.admin_call(SacMethod::Trust.name(), address, None),
            params.into(),
        )
        .await
    }
    /// Submit a change of administrator.
    pub async fn set_admin(
        &self,
        new_admin: &ScAddress,
        params: impl Into<TokenInvocation>,
    ) -> Result<Submission> {
        self.submit(
            self.admin_call(SacMethod::SetAdmin.name(), new_admin, None),
            params.into(),
        )
        .await
    }
    /// Submit an authorization change for a holder.
    pub async fn set_authorized(
        &self,
        id: &ScAddress,
        authorize: bool,
        params: impl Into<TokenInvocation>,
    ) -> Result<Submission> {
        self.submit(
            self.admin_call(
                SacMethod::SetAuthorized.name(),
                id,
                Some(ScVal::Bool(authorize)),
            ),
            params.into(),
        )
        .await
    }
    /// Submit an administrative mint denominated in integer token units.
    pub async fn mint(
        &self,
        to: &ScAddress,
        amount: i128,
        params: impl Into<TokenInvocation>,
    ) -> Result<Submission> {
        self.submit(
            self.admin_call(SacMethod::Mint.name(), to, Some(amount.into())),
            params.into(),
        )
        .await
    }
    /// Submit an administrative clawback denominated in integer token units.
    pub async fn clawback(
        &self,
        from: &ScAddress,
        amount: i128,
        params: impl Into<TokenInvocation>,
    ) -> Result<Submission> {
        self.submit(
            self.admin_call(SacMethod::Clawback.name(), from, Some(amount.into())),
            params.into(),
        )
        .await
    }
}
