use super::*;
use auth::{OperationThreshold::*, SignatureRequirement, classic_threshold};
use std::error::Error;
fn op(body: OperationBody) -> Operation {
    Operation {
        source_account: None,
        body,
    }
}

#[test]
fn absent_threshold_cause() {
    let e = AUTH_COT_000.failure();
    assert!(e.source().is_none());
    assert!(e.meta.is_none());
}

#[test]
fn retained_threshold_cause() {
    let e = AUTH_COT_001.caused_by(std::io::Error::other("source"));
    assert_eq!(e.source().unwrap().to_string(), "source");
}

#[test]
fn zero_weight_is_explicit() {
    let body = OperationBody::SetOptions(SetOptionsOp {
        master_weight: Some(0),
        ..Default::default()
    });
    assert_eq!(classic_threshold(&op(body)).unwrap().threshold, High);
}

#[test]
fn zero_threshold_is_explicit() {
    let body = OperationBody::SetOptions(SetOptionsOp {
        high_threshold: Some(0),
        ..Default::default()
    });
    assert_eq!(classic_threshold(&op(body)).unwrap().threshold, High);
}

#[test]
fn soroban_has_separate_requirements() {
    assert_eq!(classic_threshold(&hosted(vec![])), None);
}

#[test]
fn omitted_source_means_transaction_source() {
    let requirement = classic_threshold(&op(OperationBody::Payment(Default::default()))).unwrap();
    assert_eq!(
        requirement,
        SignatureRequirement::from_source(None, Medium).unwrap()
    );
    assert_eq!(requirement.address, None);
}

#[test]
fn account_source_is_preserved() {
    let mut operation = op(OperationBody::Payment(Default::default()));
    operation.source_account = Some(local().public_key().into());
    let req = classic_threshold(&operation).unwrap();
    assert_eq!(req.address, Some(local().public_key()));
    assert_eq!(
        req,
        SignatureRequirement::from_source(Some(&oracle("publicKey")), Medium).unwrap()
    );
}

#[test]
fn muxed_source_uses_base_account() {
    let mut operation = op(OperationBody::Payment(Default::default()));
    let m = muxed_account(&local().public_key(), 12);
    operation.source_account = Some(m.clone());
    let req = classic_threshold(&operation).unwrap();
    assert_eq!(req.address, Some(local().public_key()));
    assert_eq!(
        req,
        SignatureRequirement::from_source(Some(&m.to_string()), Medium).unwrap()
    );
}

#[test]
fn low_threshold_for_trust_and_sequence() {
    assert_eq!(
        classic_threshold(&op(OperationBody::AllowTrust(Default::default())))
            .unwrap()
            .threshold,
        Low
    );
    assert_eq!(
        classic_threshold(&op(OperationBody::BumpSequence(Default::default())))
            .unwrap()
            .threshold,
        Low
    );
    assert_eq!(
        classic_threshold(&op(OperationBody::SetTrustLineFlags(Default::default())))
            .unwrap()
            .threshold,
        Low
    );
}

#[test]
fn ordinary_options_are_medium() {
    assert_eq!(
        classic_threshold(&op(OperationBody::SetOptions(Default::default())))
            .unwrap()
            .threshold,
        Medium
    );
    assert_eq!(
        classic_threshold(&op(OperationBody::EndSponsoringFutureReserves))
            .unwrap()
            .threshold,
        Medium
    );
}

#[test]
fn merging_requires_high_threshold() {
    assert_eq!(
        classic_threshold(&op(OperationBody::AccountMerge(
            local().public_key().into()
        )))
        .unwrap()
        .threshold,
        High
    );
}

#[test]
fn changing_signers_requires_high_threshold() {
    let body = OperationBody::SetOptions(SetOptionsOp {
        signer: Some(Default::default()),
        ..Default::default()
    });
    assert_eq!(classic_threshold(&op(body)).unwrap().threshold, High);
}

#[test]
fn invalid_source_is_typed() {
    let err = SignatureRequirement::from_source(Some("bad"), Medium).unwrap_err();
    assert!(err.is(AUTH_COT_001));
    assert!(err.source().is_some());
}

#[test]
fn empty_source_is_omitted() {
    assert_eq!(
        SignatureRequirement::from_source(Some(""), Low)
            .unwrap()
            .address,
        None
    );
}
