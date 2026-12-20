use super::*;
fn evidence(kind: TargetKind) -> VerificationTargetEvidence {
    VerificationTargetEvidence {
        kind,
        contract_id: None,
        label: None,
        wasm_hash: None,
        wasm_length: None,
        external_reference: None,
        last_modified_ledger_seq: None,
        observed_at: verification_timestamp(),
    }
}
#[test]
fn direct_external_reference_cannot_be_a_stellar_asset() {
    assert!(
        stellar_asset(evidence(TargetKind::ExternalRef), None)
            .unwrap_err()
            .is(BLDV_052)
    );
}
#[test]
fn stellar_asset_uses_instance_observation() {
    let obs = Observation {
        observed_at_ledger: 14,
        last_modified_ledger_seq: Some(12),
        live_until_ledger_seq: None,
    };
    let asset = stellar_asset(evidence(TargetKind::ContractId), Some(obs)).unwrap();
    assert_eq!(asset.evidence().last_modified_ledger_seq, Some(12));
}
