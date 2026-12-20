use super::*;
use stellar_colibri::{
    TransactionBuilder,
    auth::OperationThreshold::*,
    processes::{EnvelopeRequirement, envelope_signing_requirements},
    wrap_fee_bump,
};
fn other() -> AccountId {
    account_id([73; 32])
}
fn merge(source: Option<MuxedAccount>) -> Operation {
    Operation {
        source_account: source,
        body: OperationBody::AccountMerge(local().public_key().into()),
    }
}

#[test]
fn explicit_host_source() {
    let mut operation = hosted(vec![]);
    operation.source_account = Some(other().into());
    let e = TransactionBuilder::new(local().public_key())
        .sequence(0)
        .operation(operation)
        .build()
        .unwrap();
    let requirements = envelope_signing_requirements(&e);
    assert_eq!(
        requirements,
        [
            EnvelopeRequirement {
                address: local().public_key(),
                threshold: Medium
            },
            EnvelopeRequirement {
                address: other(),
                threshold: Medium
            }
        ]
    );
}

#[test]
fn minimal_transaction() {
    assert_eq!(
        envelope_signing_requirements(&tx()),
        [EnvelopeRequirement {
            address: local().public_key(),
            threshold: Medium
        }]
    );
}

#[test]
fn outer_fee_payer_only() {
    let bump = wrap_fee_bump(&tx(), other(), 101).unwrap();
    assert_eq!(
        envelope_signing_requirements(&bump),
        [EnvelopeRequirement {
            address: other(),
            threshold: Low
        }]
    );
}

#[test]
fn normalizes_source() {
    let e = TransactionBuilder::new(muxed_account(&other(), 88))
        .sequence(0)
        .operation(hosted(vec![]))
        .build()
        .unwrap();
    assert_eq!(
        envelope_signing_requirements(&e),
        [EnvelopeRequirement {
            address: other(),
            threshold: Medium
        }]
    );
}

#[test]
fn normalizes_bump_source() {
    let e = wrap_fee_bump(&tx(), muxed_account(&other(), 93), 220).unwrap();
    assert_eq!(
        envelope_signing_requirements(&e),
        [EnvelopeRequirement {
            address: other(),
            threshold: Low
        }]
    );
}

#[test]
fn highest_threshold_per_account() {
    let e = TransactionBuilder::new(local().public_key())
        .sequence(7)
        .operations([
            Operation {
                source_account: Some(other().into()),
                body: OperationBody::BumpSequence(Default::default()),
            },
            merge(None),
            merge(Some(other().into())),
        ])
        .build()
        .unwrap();
    let req = envelope_signing_requirements(&e);
    assert_eq!(
        req,
        [
            EnvelopeRequirement {
                address: local().public_key(),
                threshold: High
            },
            EnvelopeRequirement {
                address: other(),
                threshold: High
            }
        ]
    );
}

#[test]
fn repeated_muxed_sources_deduplicated() {
    let e = TransactionBuilder::new(muxed_account(&other(), 10))
        .sequence(7)
        .operations([
            merge(Some(muxed_account(&other(), 12))),
            merge(Some(muxed_account(&other(), 13))),
        ])
        .build()
        .unwrap();
    assert_eq!(
        envelope_signing_requirements(&e),
        [EnvelopeRequirement {
            address: other(),
            threshold: High
        }]
    );
}

#[test]
fn unsupported_envelope_type_rejected_at_decode() {
    assert!(wire::decode::<TransactionEnvelope>(u32::MAX.to_be_bytes()).is_err());
}

#[test]
fn no_operation_requirement_for_restore() {
    let e = TransactionBuilder::new(other())
        .sequence(1)
        .operation(Operation {
            source_account: None,
            body: OperationBody::RestoreFootprint(Default::default()),
        })
        .build()
        .unwrap();
    assert_eq!(
        envelope_signing_requirements(&e),
        [EnvelopeRequirement {
            address: other(),
            threshold: Medium
        }]
    );
}
