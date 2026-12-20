use super::*;
use stellar_colibri::spec::ContractMetadata;

/// An ordered key and value from an embedded contract metadata section.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContractMetadataEntry {
    /// Original metadata key.
    pub key: String,
    /// Raw text supplied by the producer.
    pub value: String,
}
impl ContractMetadataEntry {
    /// Construct one metadata item without collapsing duplicate keys.
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
        }
    }
}

/// Nonempty embedded metadata section retained for recipe selection.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ContractMetadataSection {
    /// Original metadata section index.
    pub index: usize,
    /// Ordered contents including duplicate keys.
    pub entries: Vec<ContractMetadataEntry>,
    /// Whether the section includes a `cliver` entry.
    pub contains_cli_version: bool,
}
/// All nonempty sections plus the specific one chosen for recipe interpretation.
#[skip_serializing_none]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ExtractedContractMetadata {
    /// Sections in encounter order.
    pub sections: Vec<ContractMetadataSection>,
    /// Original index selected by the CLI-version preference rule.
    pub selected_section: Option<usize>,
    /// Entries of the selected section, empty if none was present.
    pub entries: Vec<ContractMetadataEntry>,
}
/// Prefer the first CLI-marked section, falling back to the last non-empty
/// section. Preserve physical indices and the order of repeated metadata.
pub fn extract_contract_metadata_sections(wasm: &[u8]) -> Result<ExtractedContractMetadata> {
    let raw = ContractMetadata::from_wasm(wasm).map_err(|e| {
        if e.is(CONTR_016) {
            BLDV_003.error("Invalid target Wasm").with_cause(e)
        } else {
            let index = e.data().and_then(|d| d.get("sectionIndex")).cloned();
            BLDV_004.data(json!({"section":index})).with_cause(e)
        }
    })?;
    let sections: Vec<_> = raw
        .sections
        .into_iter()
        .filter(|s| !s.entries.is_empty())
        .map(|s| ContractMetadataSection {
            index: s.index,
            contains_cli_version: s.entries.iter().any(|e| e.key == "cliver"),
            entries: s
                .entries
                .into_iter()
                .map(|e| ContractMetadataEntry::new(e.key, e.value))
                .collect(),
        })
        .collect();
    let chosen = sections
        .iter()
        .find(|s| s.contains_cli_version)
        .or_else(|| sections.last());
    Ok(ExtractedContractMetadata {
        selected_section: chosen.map(|s| s.index),
        entries: chosen.map(|s| s.entries.clone()).unwrap_or_default(),
        sections,
    })
}
/// Return just the selected section’s entries using the standard selection rule.
pub fn extract_contract_metadata(wasm: &[u8]) -> Result<Vec<ContractMetadataEntry>> {
    extract_contract_metadata_sections(wasm).map(|m| m.entries)
}
/// Remove recognized URL credentials from source metadata before including it in
/// evidence.
pub fn metadata_entries_for_evidence(
    entries: &[ContractMetadataEntry],
) -> Vec<ContractMetadataEntry> {
    entries
        .iter()
        .map(|e| {
            if e.key == "source_uri" {
                ContractMetadataEntry::new(
                    "source_uri",
                    redact_url_credentials(&e.value).unwrap_or_else(|| "<invalid-uri>".into()),
                )
            } else {
                e.clone()
            }
        })
        .collect()
}
