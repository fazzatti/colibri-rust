//! SEP-46 metadata and SEP-47 declarations. Claims do not imply conformance.
use super::{custom_sections, decode_section};
use crate::{Result, error::codes::*, xdr::ScMetaEntry};
use serde::{Deserialize, Serialize};
use serde_json::json;

const MAX_SAFE: u64 = (1 << 53) - 1;

/// Contract metadata in both original section and flattened entry order.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractMetadata {
    /// All decoded sections with their individual entry lists.
    pub sections: Vec<MetadataSection>,
    /// All entries in encounter order, including duplicate keys.
    pub entries: Vec<MetadataEntry>,
}
/// One embedded contract metadata section.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetadataSection {
    /// Position among the metadata sections.
    pub index: usize,
    /// Entries in the order encoded in this section.
    pub entries: Vec<MetadataEntry>,
}
/// Original key and value paired with their position in the Wasm metadata.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MetadataEntry {
    /// Metadata key before any interpretation.
    pub key: String,
    /// Unmodified metadata text.
    pub value: String,
    /// Position of the containing metadata section.
    pub section_index: usize,
    /// Position within the section.
    pub entry_index: usize,
}

impl ContractMetadata {
    /// Decode embedded contract metadata and retain repeated sections and keys.
    pub fn from_wasm(wasm: &[u8]) -> Result<Self> {
        let raw = custom_sections(wasm, "contractmetav0", CONTR_016)?;
        let mut result = Self::default();
        for (index, data) in raw.into_iter().enumerate() {
            let values = decode_section::<ScMetaEntry>(data, index, CONTR_017)?;
            let entries: Vec<_> = values
                .into_iter()
                .enumerate()
                .map(
                    |(entry_index, ScMetaEntry::ScMetaV0(value))| MetadataEntry {
                        key: value.key.to_utf8_string_lossy(),
                        value: value.val.to_utf8_string_lossy(),
                        section_index: index,
                        entry_index,
                    },
                )
                .collect();
            result.entries.extend_from_slice(&entries);
            result.sections.push(MetadataSection { index, entries });
        }
        Ok(result)
    }
    /// Analyze comma-separated `sep` entries independently of ABI compatibility.
    pub fn sep_claims(&self) -> SepClaimAnalysis {
        let mut report = SepClaimAnalysis::default();
        for entry in self.entries.iter().filter(|e| e.key == "sep") {
            for (i, value) in entry.value.split(',').enumerate() {
                report.record(entry, i, value);
            }
        }
        report
    }
}

/// Valid, duplicate and rejected standards claims from the metadata.
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SepClaimAnalysis {
    /// Distinct accepted SEP numbers in order of first appearance.
    pub seps: Vec<u64>,
    /// All valid occurrences, including repeats.
    pub claims: Vec<SepClaim>,
    /// Invalid declarations with their original positions.
    pub invalid_claims: Vec<InvalidSepClaim>,
}
/// One accepted numeric claim and its supporting metadata.
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SepClaim {
    /// Positive SEP identifier.
    pub sep: u64,
    /// Zero-based position within the comma-separated value.
    pub value_index: usize,
    /// Metadata entry containing this declaration.
    pub metadata: MetadataEntry,
}
/// A rejected token retained for diagnostic reporting.
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvalidSepClaim {
    /// Rejected text including original whitespace.
    pub value: String,
    /// Specific validation failure.
    pub reason: InvalidSepClaimReason,
    /// Position within the original comma-separated entry.
    pub value_index: usize,
    /// Complete containing metadata record.
    pub metadata: MetadataEntry,
}
/// Reason a declared SEP identifier cannot be interpreted portably.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum InvalidSepClaimReason {
    /// Empty item in a claim list.
    Empty,
    /// Expected a positive decimal integer without leading zeros.
    InvalidIdentifier,
    /// Number exceeds the cross-language safe integer range.
    UnsafeIdentifier,
}
fn identifier(text: &str) -> std::result::Result<u64, InvalidSepClaimReason> {
    use InvalidSepClaimReason::*;
    if text.is_empty() {
        return Err(Empty);
    }
    if text.starts_with('0') || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(InvalidIdentifier);
    }
    text.parse()
        .ok()
        .filter(|v| *v <= MAX_SAFE)
        .ok_or(UnsafeIdentifier)
}
impl SepClaimAnalysis {
    fn record(&mut self, entry: &MetadataEntry, value_index: usize, value: &str) {
        let metadata = entry.clone();
        match identifier(value) {
            Ok(sep) => {
                if !self.seps.contains(&sep) {
                    self.seps.push(sep);
                }
                self.claims.push(SepClaim {
                    sep,
                    value_index,
                    metadata,
                });
            }
            Err(reason) => self.invalid_claims.push(InvalidSepClaim {
                value: value.into(),
                reason,
                value_index,
                metadata,
            }),
        }
    }
    /// Check a valid numeric SEP against declared claims. ABI conformance is independent.
    pub fn claims(&self, sep: u64) -> Result<bool> {
        if !(1..=MAX_SAFE).contains(&sep) {
            return Err(CONTR_018.data(json!({"sep":sep})));
        }
        Ok(self.seps.contains(&sep))
    }
}
