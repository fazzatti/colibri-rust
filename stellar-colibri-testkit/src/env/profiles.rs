use super::*;

/// Offline protocol 30 settings. These select ledger parameters, never remote URLs or signing keys.
/// Each preset starts with empty accounts and storage. The standalone passphrase is unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NetworkPreset {
    /// The standalone protocol 30 Quickstart used by this workspace.
    Quickstart,
    /// Stellar Testnet at ledger 6,512,468.
    Testnet,
    /// Stellar public network at ledger 66,258,900.
    Mainnet,
}

impl NetworkPreset {
    fn settings(self) -> &'static str {
        match self {
            Self::Quickstart => include_str!("profiles/quickstart.xdr"),
            Self::Testnet => include_str!("profiles/testnet.xdr"),
            Self::Mainnet => include_str!("profiles/mainnet.xdr"),
        }
    }

    fn operations(self) -> u32 {
        match self {
            Self::Quickstart => 100,
            Self::Testnet => 200,
            Self::Mainnet => 1000,
        }
    }
}

/// Per-close overrides for testing surge pricing. An absent limit uses the selected network.
/// Pending queue capacity is a separate admission limit. All explicit limits must be positive.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct SurgeLimits {
    /// Classic operations per ledger, including the outer operation of a fee bump.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classic_operations: Option<u32>,
    /// Optional additional ceiling on operations in transactions that use the DEX.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dex_operations: Option<u32>,
    /// Soroban envelopes per ledger. Replaces the initial ContractExecutionLanes setting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub soroban_transactions: Option<u32>,
}

impl SurgeLimits {
    pub(super) fn is_default(&self) -> bool {
        *self == Self::default()
    }

    pub(super) fn validate(&self) -> EnvResult<()> {
        let limits = [
            self.classic_operations,
            self.dex_operations,
            self.soroban_transactions,
        ];
        require(!limits.contains(&Some(0)), "zero surge limit")
    }
}

impl EnvConfig {
    pub(crate) fn operations(&self) -> u32 {
        self.surge
            .classic_operations
            .unwrap_or_else(|| self.preset.map_or(100, NetworkPreset::operations))
    }

    pub(crate) fn install(&self, book: &mut Book) {
        // Retain the original standalone defaults for callers without an explicit preset.
        let settings = self
            .preset
            .map_or(include_str!("protocol30.xdr"), NetworkPreset::settings);
        for line in settings.lines() {
            let mut entry = decode(line).expect("checked protocol settings");
            if let LedgerEntryData::ConfigSetting(ConfigSettingEntry::ContractExecutionLanes(
                lanes,
            )) = &mut entry
            {
                lanes.ledger_max_tx_count = self
                    .surge
                    .soroban_transactions
                    .unwrap_or(lanes.ledger_max_tx_count);
            }
            book.put(entry);
        }
    }
}

impl StellarEnv {
    /// Start an empty local ledger with the preset's fees, limits, rent and archival policy.
    /// To customize the genesis time, queue or closing policy set [EnvConfig::preset] directly.
    pub fn for_network(preset: NetworkPreset) -> Self {
        Self::with_config(EnvConfig {
            preset: Some(preset),
            ..Default::default()
        })
        .expect("valid preset")
    }

    /// Read an active XDR setting, including changes from [Self::configure].
    /// Returns None if this setting is absent.
    pub fn setting(&self, id: ConfigSettingId) -> Option<ConfigSettingEntry> {
        self.state().book.setting(id).cloned()
    }
}

fn stored_keys() -> impl Iterator<Item = LedgerKey> {
    // Delta settings describe upgrades. They are never stored on the ledger.
    ConfigSettingId::VARIANTS
        .into_iter()
        .filter(|id| {
            !matches!(
                id,
                ConfigSettingId::FrozenLedgerKeysDelta | ConfigSettingId::FreezeBypassTxsDelta
            )
        })
        .map(|config_setting_id| {
            LedgerKey::ConfigSetting(LedgerKeyConfigSetting { config_setting_id })
        })
}

impl StellarEnv {
    /// Build the JSON parameters for a single read-only `getLedgerEntries` request
    /// for all protocol 30 configuration entries, including rent samples.
    /// This method performs no I/O. Pass the RPC result to [Self::load_settings].
    pub fn settings_request() -> Value {
        json!({"keys":stored_keys().map(|k| b64(&k)).collect::<Vec<_>>()})
    }

    /// Atomically load a complete protocol 30 `getLedgerEntries` result in base64
    /// format. Duplicate, missing, mismatched and invalid settings are rejected
    /// before any edits become visible. Existing contract and account data, the
    /// signing domain, the clock and header fields such as base fee do not change.
    /// This replaces any previous fee or Soroban lane overrides in the settings.
    /// Take a snapshot after loading to reuse the same moving rent window offline.
    pub fn load_settings(&self, response: &Value) -> EnvResult<()> {
        let rows = response["entries"]
            .as_array()
            .ok_or_else(|| invalid("expected network settings"))?;
        let mut expected = stored_keys().collect::<std::collections::BTreeSet<_>>();
        let mut updates = Vec::new();
        for row in rows {
            let key: LedgerKey = decode(row["key"].as_str().unwrap_or_default())?;
            let data: LedgerEntryData = decode(row["xdr"].as_str().unwrap_or_default())?;
            require(
                expected.remove(&key) && data.to_key() == key,
                "unexpected or duplicate setting",
            )?;
            updates.push(data);
        }
        require(expected.is_empty(), "incomplete network settings")?;
        self.apply_settings(updates)
    }

    pub(super) fn apply_settings(
        &self,
        updates: impl IntoIterator<Item = LedgerEntryData>,
    ) -> EnvResult<()> {
        let mut state = self.state();
        let mut next = state.book.clone();
        for update in updates {
            next.put(update);
        }
        next.validate_config()?;
        state.check_pending_limits(&next)?;
        state.book = next;
        Ok(())
    }
}
