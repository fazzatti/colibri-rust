use super::*;

/// Rates in stroops used by the protocol fee functions. Obtain the current rates with
/// [StellarEnv::fees], change selected fields and apply using [StellarEnv::set_fees].
/// For rent and resource limits, use [StellarEnv::configure] with an XDR setting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FeeSchedule {
    /// Minimum inclusion bid per operation.
    pub base: u32,
    /// Cost per 10,000 CPU instructions.
    pub instructions: i64,
    /// Flat fee per entry loaded from disk.
    pub read_entry: i64,
    /// Flat fee per ledger entry written.
    pub write_entry: i64,
    /// Fee per KiB of disk reads.
    pub read_kib: i64,
    /// Fee per KiB written.
    pub write_kib: i64,
    /// Fee per KiB in transaction history.
    pub history_kib: i64,
    /// Fee per KiB of contract events and return value.
    pub events_kib: i64,
    /// Fee per KiB of transaction bandwidth.
    pub bandwidth_kib: i64,
}
impl StellarEnv {
    /// Read the active fee schedule. The protocol functions handle rounding and refunds.
    pub fn fees(&self) -> FeeSchedule {
        let s = self.state();
        let f = s.book.settings().fee_configuration;
        FeeSchedule {
            base: s.cfg.base_fee,
            instructions: f.fee_per_instruction_increment,
            read_entry: f.fee_per_disk_read_entry,
            write_entry: f.fee_per_write_entry,
            read_kib: f.fee_per_disk_read_1kb,
            write_kib: f.fee_per_write_1kb,
            history_kib: f.fee_per_historical_1kb,
            events_kib: f.fee_per_contract_event_1kb,
            bandwidth_kib: f.fee_per_transaction_size_1kb,
        }
    }
    /// Atomically update the inclusion price and Soroban rates, retaining all resource limits.
    /// Start with [Self::fees] to preserve unrelated prices. Invalid schedules leave the
    /// previous configuration intact. Simulate again before signing under the new rates.
    ///
    /// ```rust
    /// use stellar_colibri_testkit::env::StellarEnv;
    /// let env = StellarEnv::new();
    /// let mut rates = env.fees();
    /// rates.base = 250;
    /// rates.instructions *= 2;
    /// env.set_fees(&rates)?;
    /// assert_eq!(env.fees(), rates);
    /// # Ok::<(), stellar_colibri_testkit::env::EnvError>(())
    /// ```
    pub fn set_fees(&self, rates: &FeeSchedule) -> EnvResult<()> {
        let mut s = self.state();
        let mut book = s.book.clone();
        book.header.base_fee = rates.base;
        for entry in Arc::make_mut(&mut book.entries).values_mut() {
            if let LedgerEntryData::ConfigSetting(c) = &mut entry.data {
                let old = c.clone();
                rates.update(c);
                if old != *c {
                    entry.last_modified_ledger_seq = book.header.ledger_seq;
                }
            }
        }
        book.validate_config()?;
        s.book = book;
        s.cfg.base_fee = rates.base;
        Ok(())
    }
}
impl FeeSchedule {
    fn update(&self, c: &mut ConfigSettingEntry) {
        use ConfigSettingEntry::*;
        match c {
            ContractComputeV0(v) => v.fee_rate_per_instructions_increment = self.instructions,
            ContractLedgerCostV0(v) => {
                v.fee_disk_read_ledger_entry = self.read_entry;
                v.fee_write_ledger_entry = self.write_entry;
                v.fee_disk_read1_kb = self.read_kib;
            }
            ContractLedgerCostExtV0(v) => v.fee_write1_kb = self.write_kib,
            ContractHistoricalDataV0(v) => v.fee_historical1_kb = self.history_kib,
            ContractEventsV0(v) => v.fee_contract_events1_kb = self.events_kib,
            ContractBandwidthV0(v) => v.fee_tx_size1_kb = self.bandwidth_kib,
            _ => {}
        }
    }
}
impl Book {
    pub fn setting(&self, id: ConfigSettingId) -> Option<&ConfigSettingEntry> {
        let key = LedgerKey::ConfigSetting(LedgerKeyConfigSetting {
            config_setting_id: id,
        });
        match self.entries.get(&key).map(|e| &e.data) {
            Some(LedgerEntryData::ConfigSetting(c)) => Some(c),
            _ => None,
        }
    }
    pub fn validate_prices(&self) -> EnvResult<()> {
        let Some(ConfigSettingEntry::ContractLedgerCostV0(c)) =
            self.setting(ConfigSettingId::ContractLedgerCostV0)
        else {
            return Err(invalid("missing ledger costs"));
        };
        require(
            c.soroban_state_target_size_bytes > 0
                && c.rent_fee1_kb_soroban_state_size_high >= 0
                && c.rent_fee1_kb_soroban_state_size_high >= c.rent_fee1_kb_soroban_state_size_low,
            "invalid rent curve",
        )
    }
}
