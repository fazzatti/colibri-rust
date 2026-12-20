use super::*;

/// Evidence for one successful network load, including separate ledger reads when
/// applicable.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadedContractSnapshot {
    /// Resolved content hash checked against the downloaded bytes.
    pub wasm_hash: Hash,
    /// Ledger at which the contract code was read.
    pub observed_at_ledger: u32,
    /// Bound contract address, if the load followed a deployed instance.
    pub contract_id: Option<ContractId>,
    /// Executable declaration before resolving an external reference.
    pub executable: ContractExecutable,
    /// Instance lookup provenance, when applicable.
    pub instance: Option<Observation>,
    /// External tag lookup provenance, when applicable.
    pub reference: Option<Observation>,
}

pub(super) fn missing_instance(error: ColibriError) -> ColibriError {
    if error.is(LDE_009) {
        CONTR_009.caused_by(error)
    } else {
        error
    }
}
/// Choose a contract ID explicitly or bind matching to this instance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorScope {
    /// Restrict mapping to the current bound address.
    ThisContract,
    /// Provide an explicit emitter-matching rule.
    Match(MatchStrategy),
}
impl From<MatchStrategy> for ErrorScope {
    fn from(strategy: MatchStrategy) -> Self {
        Self::Match(strategy)
    }
}
impl Contract {
    async fn resolve(&self) -> Result<ResolvedContractExecutable> {
        let ledger = self.client.ledger_entries();
        if let Some(id) = &self.id {
            return ledger
                .resolve_contract_executable(id)
                .await
                .map_err(missing_instance);
        }
        if let Some(r) = &self.reference {
            return ledger.resolve_external_reference(r.clone()).await;
        }
        let hash = self.hash.as_ref().ok_or_else(|| CONTR_015.failure())?;
        Ok(ResolvedContractExecutable {
            contract_id: None,
            executable: ContractExecutable::Wasm(hash.clone()),
            resolved_wasm_hash: Some(hash.clone()),
            instance: None,
            reference: None,
        })
    }
    async fn fetch_code(&self) -> Result<(Entry<ContractCodeEntry>, LoadedContractSnapshot)> {
        let resolved = self.resolve().await?;
        let hash = resolved
            .resolved_wasm_hash
            .ok_or_else(|| CONTR_014.failure())?;
        let code = self
            .client
            .ledger_entries()
            .get(keys::contract_code(hash.clone()))
            .await?
            .ok_or_else(|| CONTR_010.data(json!({"wasmHash":hex::encode(hash.0)})))?;
        let snapshot = LoadedContractSnapshot {
            wasm_hash: hash,
            observed_at_ledger: code.observation.observed_at_ledger,
            contract_id: resolved.contract_id,
            executable: resolved.executable,
            instance: resolved.instance,
            reference: resolved.reference,
        };
        Ok((code, snapshot))
    }
    /// Resolve the current executable and fetch its code entry without updating the
    /// handle.
    pub async fn code(&self) -> Result<Entry<ContractCodeEntry>> {
        self.fetch_code().await.map(|v| v.0)
    }
    /// Replace the spec from the retained local Wasm after successful decoding.
    pub fn load_spec_from_wasm(&mut self) -> Result<&Spec> {
        let spec = Spec::from_wasm(self.wasm()?)?;
        Ok(self.replace_spec(spec))
    }
    /// Resolve and hash-check the latest Wasm before atomically replacing the loaded
    /// state. Existing state survives a failed refresh.
    pub async fn load_spec_from_network(&mut self) -> Result<&Spec> {
        let (code, snapshot) = self.fetch_code().await?;
        let bytes: Arc<[u8]> = code.value.code.into_vec().into();
        if crate::hash(&bytes) != snapshot.wasm_hash.0 {
            return Err(CONTR_010.error("Contract code does not match the resolved Wasm hash"));
        }
        let spec = Spec::from_wasm(&bytes)?;
        self.wasm = Some(bytes);
        self.hash = Some(snapshot.wasm_hash.clone());
        self.snapshot = Some(snapshot);
        Ok(self.replace_spec(spec))
    }
    /// Reuse a supplied spec or load one, preferring available local Wasm.
    pub async fn ensure_spec(&mut self) -> Result<&Spec> {
        if self.spec.is_some() {
            return self.spec();
        }
        if self.wasm.is_some() {
            self.load_spec_from_wasm()
        } else {
            self.load_spec_from_network().await
        }
    }
    /// Load the contract’s error definitions and install a matcher on both pipelines.
    pub async fn load_contract_errors(
        &mut self,
        scope: impl Into<ErrorScope>,
    ) -> Result<ContractErrorMap> {
        self.install_contract_errors(scope.into()).await
    }
    fn check_error_ownership(&self) -> Result<()> {
        let matcher =
            |p: &dyn crate::TransactionPlugin| p.id() == plugins::CONTRACT_ERROR_MATCHER_PLUGIN_ID;
        if self.invoke_pipe.plugins().any(matcher) || self.read_pipe.plugins().any(matcher) {
            return Err(CONTR_012.failure());
        }
        Ok(())
    }
    async fn install_contract_errors(&mut self, scope: ErrorScope) -> Result<ContractErrorMap> {
        self.check_error_ownership()?;
        let errors = plugins::extract_contract_error_map(self.ensure_spec().await?)?;
        self.apply_error_map(scope, errors)
    }
    /// Install prepared or customized messages without loading metadata. A
    /// caller-installed matcher on either pipeline retains ownership.
    pub fn install_error_map(
        &mut self,
        scope: impl Into<ErrorScope>,
        errors: ContractErrorMap,
    ) -> Result<()> {
        self.check_error_ownership()
            .and_then(|()| self.apply_error_map(scope.into(), errors).map(drop))
    }
    fn apply_error_map(
        &mut self,
        scope: ErrorScope,
        errors: ContractErrorMap,
    ) -> Result<ContractErrorMap> {
        if !errors.is_empty() {
            let strategy = match scope {
                ErrorScope::ThisContract => MatchStrategy::Contract(self.id()?.clone()),
                ErrorScope::Match(s) => s,
            };
            let plugin = ContractErrorMatcher::ordered([ErrorMatcher {
                strategy,
                errors: errors.clone(),
            }]);
            self.invoke_pipe = self.invoke_pipe.with_plugin(plugin.clone());
            self.read_pipe = self.read_pipe.with_plugin(plugin);
        }
        Ok(errors)
    }
}
