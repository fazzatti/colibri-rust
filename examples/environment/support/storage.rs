//! A complete contract data entry for testing storage without deploying a guest.
use stellar_colibri_testkit::env::xdr::*;

pub fn data(durability: ContractDataDurability) -> LedgerEntry {
    LedgerEntry {
        last_modified_ledger_seq: 40,
        data: LedgerEntryData::ContractData(ContractDataEntry {
            contract: ScAddress::Contract(ContractId(Hash([7; 32]))),
            key: ScVal::U32(1),
            val: ScVal::I32(42),
            durability,
            ..Default::default()
        }),
        ..Default::default()
    }
}
