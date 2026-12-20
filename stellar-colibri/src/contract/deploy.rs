use super::calls::{arguments, host_function};
use super::*;

/// Constructor arguments for a create-contract-v2 operation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ConstructorArgs {
    /// Send an empty argument vector.
    #[default]
    None,
    /// Supply already encoded positional Soroban values.
    Raw(Vec<ScVal>),
    /// Encode named arguments using the spec’s `__constructor` declaration.
    Named(Value),
}
/// Optional deterministic salt and initialization arguments.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeployOptions {
    /// Caller-supplied salt. Omission selects a fresh random value.
    pub salt: Option<[u8; 32]>,
    /// Arguments passed once to the deployed contract’s constructor.
    pub args: ConstructorArgs,
}
impl DeployOptions {
    /// Choose the exact 32-byte salt used to derive the contract ID.
    #[must_use]
    pub fn salt(mut self, salt: [u8; 32]) -> Self {
        self.salt = Some(salt);
        self
    }
    /// Supply named constructor fields for spec-based encoding.
    #[must_use]
    pub fn constructor(mut self, args: Value) -> Self {
        self.args = ConstructorArgs::Named(args);
        self
    }
    /// Supply constructor arguments directly in contract ABI order.
    #[must_use]
    pub fn raw_constructor(mut self, args: Vec<ScVal>) -> Self {
        self.args = ConstructorArgs::Raw(args);
        self
    }
}
/// Build a host-function operation that uploads the given Wasm.
pub fn upload_operation(bytes: &[u8]) -> Result<Operation> {
    bytes
        .try_into()
        .map(|wasm| {
            host_function(
                HostFunction::UploadContractWasm(wasm),
                Default::default(),
                None,
            )
        })
        .map_err(Into::into)
}
/// Convert a classic deployment source to an address while retaining a muxed ID.
pub fn deployment_source(source: &MuxedAccount) -> ScAddress {
    match source {
        MuxedAccount::Ed25519(key) => ScAddress::Account(crate::strkey::account_id(key.0)),
        MuxedAccount::MuxedEd25519(key) => ScAddress::MuxedAccount(MuxedEd25519Account {
            id: key.id,
            ed25519: key.ed25519.clone(),
        }),
    }
}
impl Contract {
    /// Upload local code and store its hash from the confirmed result.
    pub async fn upload_wasm(&mut self, config: TransactionConfig) -> Result<Submission> {
        let op = self.wasm().and_then(upload_operation)?;
        let submission = self
            .invoke_pipe
            .run(config.operation(op))
            .await
            .map_err(|e| CONTR_004.caused_by(e))?;
        let hash = submission
            .wasm_hash()
            .and_then(|s| keys::parse_hash(&s))
            .map_err(|e| CONTR_004.caused_by(e))?;
        self.hash = Some(hash);
        Ok(submission)
    }
    fn deploy_executable(&self) -> Result<ContractExecutable> {
        if let Some(reference) = &self.reference {
            if !matches!(reference.executable_owner, ScAddress::Contract(_)) {
                return Err(LDE_016.failure());
            }
            return Ok(ContractExecutable::ExternalRef(reference.clone()));
        }
        self.wasm_hash().cloned().map(ContractExecutable::Wasm)
    }
    fn constructor_args(&self, args: ConstructorArgs) -> Result<VecM<ScVal>> {
        match args {
            ConstructorArgs::None => Ok(Default::default()),
            ConstructorArgs::Raw(raw) => arguments(raw),
            ConstructorArgs::Named(named) => self
                .spec()?
                .encode_arguments("__constructor", &named)
                .and_then(arguments),
        }
    }
    /// Construct a create-contract-v2 operation for the current code hash or external
    /// reference.
    pub fn deploy_operation(
        &self,
        source: &MuxedAccount,
        options: DeployOptions,
    ) -> Result<Operation> {
        let args = CreateContractArgsV2 {
            contract_id_preimage: ContractIdPreimage::Address(ContractIdPreimageFromAddress {
                address: deployment_source(source),
                salt: Uint256(options.salt.unwrap_or_else(crate::generate_random_salt)),
            }),
            executable: self.deploy_executable()?,
            constructor_args: self.constructor_args(options.args)?,
        };
        Ok(host_function(
            HostFunction::CreateContractV2(args),
            Default::default(),
            None,
        ))
    }
    /// Deployment binds the returned contract ID only after confirmation.
    pub async fn deploy(
        &mut self,
        config: TransactionConfig,
        options: DeployOptions,
    ) -> Result<Submission> {
        let op = self
            .deploy_operation(&config.source, options)
            .map_err(|e| CONTR_008.caused_by(e))?;
        let submission = self
            .invoke_pipe
            .run(config.operation(op))
            .await
            .map_err(|e| CONTR_008.caused_by(e))?;
        let id = submission
            .contract_id()
            .map_err(|e| CONTR_008.caused_by(e))?;
        self.registry.take();
        self.id = Some(id);
        // A deployment changes the binding. Only an explicit refresh replaces the last observation.
        Ok(submission)
    }
}
