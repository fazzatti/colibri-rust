use super::*;
use stellar_colibri::transaction::Assembly;

fn conditions(envelope: &TransactionEnvelope) -> &Preconditions {
    let TransactionEnvelope::Tx(v) = envelope else {
        panic!("expected transaction")
    };
    &v.tx.cond
}

#[test]
fn classic_no_limit_absent_signers() {
    let ctx = Rpc::default().client().classic_pipeline().context();
    let input = cfg().timeout(0).operation(payment());
    let built = input_to_build(input, &ctx)
        .unwrap()
        .transaction
        .build_at(1_000)
        .unwrap();
    assert_eq!(tx::time_bounds(&built).unwrap().max_time, TimePoint(0));
    assert!(matches!(conditions(&built), Preconditions::Time(_)));
}

#[test]
fn soroban_no_limit_absent_signers() {
    let ctx = Rpc::default().client().invoke_pipeline().context();
    let input = cfg().timeout(0).operation(invoke());
    let built = input_to_build(input, &ctx)
        .unwrap()
        .transaction
        .build_at(1_000)
        .unwrap();
    let assembled = Assembly {
        data: Some(SorobanTransactionData::default()),
        ..Default::default()
    }
    .assemble(&built)
    .unwrap();
    assert_eq!(conditions(&assembled), conditions(&built));
    assert_eq!(tx::time_bounds(&assembled).unwrap().max_time, TimePoint(0));
    assert!(matches!(conditions(&assembled), Preconditions::Time(_)));
}

#[test]
fn classic_no_limit_empty_signers() {
    let ctx = Rpc::default().client().classic_pipeline().context();
    let mut config = cfg().timeout(0);
    config.preconditions.extra_signers = vec![];
    let built = input_to_build(config.operation(payment()), &ctx)
        .unwrap()
        .transaction
        .build_at(1_000)
        .unwrap();
    assert_eq!(tx::time_bounds(&built).unwrap().max_time, TimePoint(0));
    assert!(matches!(conditions(&built), Preconditions::Time(_)));
}

#[test]
fn soroban_no_limit_empty_signers() {
    let ctx = Rpc::default().client().invoke_pipeline().context();
    let mut config = cfg().timeout(0);
    config.preconditions.extra_signers = vec![];
    let built = input_to_build(config.operation(invoke()), &ctx)
        .unwrap()
        .transaction
        .build_at(1_000)
        .unwrap();
    let assembled = Assembly {
        data: Some(SorobanTransactionData::default()),
        ..Default::default()
    }
    .assemble(&built)
    .unwrap();
    assert_eq!(conditions(&assembled), conditions(&built));
    assert_eq!(tx::time_bounds(&assembled).unwrap().max_time, TimePoint(0));
    assert!(matches!(conditions(&assembled), Preconditions::Time(_)));
}

#[test]
fn classic_no_limit_one_signer() {
    let ctx = Rpc::default().client().classic_pipeline().context();
    let key = LocalSigner::from_seed([3; 32]).signer_key();
    let input = cfg()
        .timeout(0)
        .extra_signer(key.clone())
        .operation(payment());
    let built = input_to_build(input, &ctx)
        .unwrap()
        .transaction
        .build_at(1_000)
        .unwrap();
    assert_eq!(tx::time_bounds(&built).unwrap().max_time, TimePoint(0));
    let Preconditions::V2(pre) = conditions(&built) else {
        panic!("expected V2")
    };
    assert_eq!(pre.extra_signers.as_slice(), &[key]);
}

#[test]
fn soroban_no_limit_one_signer() {
    let ctx = Rpc::default().client().invoke_pipeline().context();
    let key = LocalSigner::from_seed([3; 32]).signer_key();
    let input = cfg()
        .timeout(0)
        .extra_signer(key.clone())
        .operation(invoke());
    let built = input_to_build(input, &ctx)
        .unwrap()
        .transaction
        .build_at(1_000)
        .unwrap();
    let assembled = Assembly {
        data: Some(SorobanTransactionData::default()),
        ..Default::default()
    }
    .assemble(&built)
    .unwrap();
    assert_eq!(conditions(&assembled), conditions(&built));
    assert_eq!(tx::time_bounds(&assembled).unwrap().max_time, TimePoint(0));
    let Preconditions::V2(pre) = conditions(&assembled) else {
        panic!("expected V2")
    };
    assert_eq!(pre.extra_signers.as_slice(), &[key]);
}

#[test]
fn classic_minute_absent_signers() {
    let ctx = Rpc::default().client().classic_pipeline().context();
    let input = cfg().timeout(60).operation(payment());
    let built = input_to_build(input, &ctx)
        .unwrap()
        .transaction
        .build_at(1_000)
        .unwrap();
    assert_eq!(tx::time_bounds(&built).unwrap().max_time, TimePoint(1_060));
    assert!(matches!(conditions(&built), Preconditions::Time(_)));
}

#[test]
fn soroban_minute_absent_signers() {
    let ctx = Rpc::default().client().invoke_pipeline().context();
    let input = cfg().timeout(60).operation(invoke());
    let built = input_to_build(input, &ctx)
        .unwrap()
        .transaction
        .build_at(1_000)
        .unwrap();
    let assembled = Assembly {
        data: Some(SorobanTransactionData::default()),
        ..Default::default()
    }
    .assemble(&built)
    .unwrap();
    assert_eq!(conditions(&assembled), conditions(&built));
    assert_eq!(
        tx::time_bounds(&assembled).unwrap().max_time,
        TimePoint(1_060)
    );
    assert!(matches!(conditions(&assembled), Preconditions::Time(_)));
}

#[test]
fn classic_minute_empty_signers() {
    let ctx = Rpc::default().client().classic_pipeline().context();
    let mut config = cfg().timeout(60);
    config.preconditions.extra_signers = vec![];
    let built = input_to_build(config.operation(payment()), &ctx)
        .unwrap()
        .transaction
        .build_at(1_000)
        .unwrap();
    assert_eq!(tx::time_bounds(&built).unwrap().max_time, TimePoint(1_060));
    assert!(matches!(conditions(&built), Preconditions::Time(_)));
}

#[test]
fn soroban_minute_empty_signers() {
    let ctx = Rpc::default().client().invoke_pipeline().context();
    let mut config = cfg().timeout(60);
    config.preconditions.extra_signers = vec![];
    let built = input_to_build(config.operation(invoke()), &ctx)
        .unwrap()
        .transaction
        .build_at(1_000)
        .unwrap();
    let assembled = Assembly {
        data: Some(SorobanTransactionData::default()),
        ..Default::default()
    }
    .assemble(&built)
    .unwrap();
    assert_eq!(conditions(&assembled), conditions(&built));
    assert_eq!(
        tx::time_bounds(&assembled).unwrap().max_time,
        TimePoint(1_060)
    );
    assert!(matches!(conditions(&assembled), Preconditions::Time(_)));
}

#[test]
fn classic_minute_one_signer() {
    let ctx = Rpc::default().client().classic_pipeline().context();
    let key = LocalSigner::from_seed([3; 32]).signer_key();
    let input = cfg()
        .timeout(60)
        .extra_signer(key.clone())
        .operation(payment());
    let built = input_to_build(input, &ctx)
        .unwrap()
        .transaction
        .build_at(1_000)
        .unwrap();
    assert_eq!(tx::time_bounds(&built).unwrap().max_time, TimePoint(1_060));
    let Preconditions::V2(pre) = conditions(&built) else {
        panic!("expected V2")
    };
    assert_eq!(pre.extra_signers.as_slice(), &[key]);
}

#[test]
fn soroban_minute_one_signer() {
    let ctx = Rpc::default().client().invoke_pipeline().context();
    let key = LocalSigner::from_seed([3; 32]).signer_key();
    let input = cfg()
        .timeout(60)
        .extra_signer(key.clone())
        .operation(invoke());
    let built = input_to_build(input, &ctx)
        .unwrap()
        .transaction
        .build_at(1_000)
        .unwrap();
    let assembled = Assembly {
        data: Some(SorobanTransactionData::default()),
        ..Default::default()
    }
    .assemble(&built)
    .unwrap();
    assert_eq!(conditions(&assembled), conditions(&built));
    assert_eq!(
        tx::time_bounds(&assembled).unwrap().max_time,
        TimePoint(1_060)
    );
    let Preconditions::V2(pre) = conditions(&assembled) else {
        panic!("expected V2")
    };
    assert_eq!(pre.extra_signers.as_slice(), &[key]);
}
