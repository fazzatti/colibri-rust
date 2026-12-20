use super::*;
/// Resolution of a direct, built-in or externally referenced contract executable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedContractExecutable {
    /// Deployed instance being inspected, absent for a standalone owner and tag.
    pub contract_id: Option<ContractId>,
    /// Original executable, retaining its external reference if present.
    pub executable: ContractExecutable,
    /// Content hash of the resolved Wasm. Built-in asset contracts have no Wasm.
    pub resolved_wasm_hash: Option<Hash>,
    /// Ledger observation for the deployed instance.
    pub instance: Option<Observation>,
    /// Independent observation for the owner’s executable tag, when resolved.
    pub reference: Option<Observation>,
}

impl LedgerEntries {
    /// Resolve the current executable, then require its contract code entry.
    pub async fn contract_code_for(
        &self,
        contract: &ContractId,
    ) -> Result<Entry<ContractCodeEntry>> {
        let resolved = self.resolve_contract_executable(contract).await?;
        self.contract_code(
            resolved
                .resolved_wasm_hash
                .ok_or_else(|| LDE_011.failure())?,
        )
        .await
    }

    /// Resolve direct Wasm, Stellar Asset and owner/tag-backed executables.
    /// Two separate observations are retained when the reference requires a second read.
    pub async fn resolve_contract_executable(
        &self,
        id: &ContractId,
    ) -> Result<ResolvedContractExecutable> {
        let e = self.contract_instance(id).await?;
        let instance = e.observation;
        let executable = e
            .instance()
            .expect("contract_instance validated the value")
            .executable
            .clone();
        let mut resolved = match executable {
            ContractExecutable::ExternalRef(reference) => {
                self.resolve_external_reference(reference).await?
            }
            other => ResolvedContractExecutable {
                resolved_wasm_hash: if let ContractExecutable::Wasm(ref hash) = other {
                    Some(hash.clone())
                } else {
                    None
                },
                executable: other,
                contract_id: None,
                instance: None,
                reference: None,
            },
        };
        resolved.contract_id = Some(id.clone());
        resolved.instance = Some(instance);
        Ok(resolved)
    }
    /// Read a persistent owner and tag reference and require an exact 32-byte code hash.
    pub async fn resolve_external_reference(
        &self,
        reference: ContractExecutableExternalRef,
    ) -> Result<ResolvedContractExecutable> {
        let ScAddress::Contract(owner) = &reference.executable_owner else {
            return Err(LDE_016.failure());
        };
        let key = keys::contract_data(
            owner,
            ScVal::ExecutableTag(reference.tag.clone()),
            ContractDataDurability::Persistent,
        );
        let entry = self.get(key).await?.ok_or_else(|| LDE_017.failure())?;
        let ScVal::Bytes(raw) = &entry.val else {
            return Err(LDE_018.failure());
        };
        let hash = raw.0.as_slice().try_into().map_err(|_| LDE_018.failure())?;
        Ok(ResolvedContractExecutable {
            executable: ContractExecutable::ExternalRef(reference),
            resolved_wasm_hash: Some(Hash(hash)),
            contract_id: None,
            instance: None,
            reference: Some(entry.observation),
        })
    }
}
