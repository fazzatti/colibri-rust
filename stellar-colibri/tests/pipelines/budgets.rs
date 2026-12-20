use super::invoke::{address, credential, delegated};
use super::*;
use stellar_colibri::{
    Assembly, TransactionFee,
    resources::{
        FeeRates, NetworkResourceSettings, ResourceLimits, ResourcePaddingRequest,
        calculate_resource_padding,
    },
};
// The two RPC transcripts differ only in delegated auth and the second simulation.
fn recommendation(fee: i64) -> SorobanTransactionData {
    SorobanTransactionData {
        resource_fee: fee,
        resources: SorobanResources {
            write_bytes: 1024,
            instructions: 1_000,
            ..Default::default()
        },
        ..Default::default()
    }
}
fn recorded_with(auth: &[SorobanAuthorizationEntry]) -> Value {
    let mut r = simulation(20_000, auth);
    r["transactionData"] = json!(text(&recommendation(20_000)));
    r
}
fn ordinary() -> Rpc {
    Rpc::new([recorded_with(&[]), latest(), pending(), invoked()])
}
fn enforcing() -> Rpc {
    let mut final_simulation = simulation(30_000, &[]);
    final_simulation["transactionData"] = json!(text(&recommendation(30_000)));
    Rpc::new([
        recorded_with(&[credential(address())]),
        latest(),
        final_simulation,
        pending(),
        invoked(),
    ])
}
fn legacy() -> TransactionFee {
    TransactionFee::from_inputs(Some("100"), None).unwrap()
}
fn fixed() -> TransactionResources {
    TransactionResources {
        resource_fee: Override(35_000),
        ..Default::default()
    }
}
fn ten_percent() -> TransactionResources {
    TransactionResources {
        resource_fee: Pad(Percent(10.0)),
        ..Default::default()
    }
}
fn writes() -> TransactionResources {
    TransactionResources {
        write_bytes: Pad(Amount(10)),
        ..Default::default()
    }
}
fn cpu() -> TransactionResources {
    TransactionResources {
        instructions: Override(2_000),
        ..Default::default()
    }
}
fn cost(tx: &TransactionEnvelope) -> (i64, i128, i64, u32, u32) {
    let TransactionEnvelope::Tx(v) = tx else {
        panic!()
    };
    let TransactionExt::V1(d) = &v.tx.ext else {
        panic!()
    };
    (
        tx::resource_fee(tx),
        tx::inclusion_fee(tx),
        tx::total_fee(tx),
        d.resources.write_bytes,
        d.resources.instructions,
    )
}

#[tokio::test]
async fn ordinary_string_without_policy() {
    let rpc = ordinary();
    rpc.client()
        .invoke(cfg().fee(legacy()).operation(invoke()))
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (20_000, 100, 20_100, 1024, 1000))
}

#[tokio::test]
async fn ordinary_string_empty_policy() {
    let rpc = ordinary();
    rpc.client()
        .invoke(
            cfg()
                .fee(legacy())
                .resources(Default::default())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (20_000, 100, 20_100, 1024, 1000))
}

#[tokio::test]
async fn ordinary_string_fixed() {
    let rpc = ordinary();
    rpc.client()
        .invoke(cfg().fee(legacy()).resources(fixed()).operation(invoke()))
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (35_000, 100, 35_100, 1024, 1000))
}

#[tokio::test]
async fn ordinary_string_padding() {
    let rpc = ordinary();
    rpc.client()
        .invoke(
            cfg()
                .fee(legacy())
                .resources(padding(5_000))
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (25_000, 100, 25_100, 1024, 1000))
}

#[tokio::test]
async fn ordinary_string_percent() {
    let rpc = ordinary();
    rpc.client()
        .invoke(
            cfg()
                .fee(legacy())
                .resources(ten_percent())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (22_000, 100, 22_100, 1024, 1000))
}

#[tokio::test]
async fn ordinary_string_writes() {
    let rpc = ordinary();
    rpc.client()
        .invoke(cfg().fee(legacy()).resources(writes()).operation(invoke()))
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (20_000, 100, 20_100, 1034, 1000))
}

#[tokio::test]
async fn ordinary_string_cpu() {
    let rpc = ordinary();
    rpc.client()
        .invoke(cfg().fee(legacy()).resources(cpu()).operation(invoke()))
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (20_000, 100, 20_100, 1024, 2000))
}

#[tokio::test]
async fn ordinary_base_without_policy() {
    let rpc = ordinary();
    rpc.client()
        .invoke(cfg().fee(Base(200)).operation(invoke()))
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (20_000, 200, 20_200, 1024, 1000))
}

#[tokio::test]
async fn ordinary_base_empty_policy() {
    let rpc = ordinary();
    rpc.client()
        .invoke(
            cfg()
                .fee(Base(200))
                .resources(Default::default())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (20_000, 200, 20_200, 1024, 1000))
}

#[tokio::test]
async fn ordinary_base_fixed() {
    let rpc = ordinary();
    rpc.client()
        .invoke(cfg().fee(Base(200)).resources(fixed()).operation(invoke()))
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (35_000, 200, 35_200, 1024, 1000))
}

#[tokio::test]
async fn ordinary_base_padding() {
    let rpc = ordinary();
    rpc.client()
        .invoke(
            cfg()
                .fee(Base(200))
                .resources(padding(5_000))
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (25_000, 200, 25_200, 1024, 1000))
}

#[tokio::test]
async fn ordinary_base_percent() {
    let rpc = ordinary();
    rpc.client()
        .invoke(
            cfg()
                .fee(Base(200))
                .resources(ten_percent())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (22_000, 200, 22_200, 1024, 1000))
}

#[tokio::test]
async fn ordinary_base_writes() {
    let rpc = ordinary();
    rpc.client()
        .invoke(cfg().fee(Base(200)).resources(writes()).operation(invoke()))
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (20_000, 200, 20_200, 1034, 1000))
}

#[tokio::test]
async fn ordinary_base_cpu() {
    let rpc = ordinary();
    rpc.client()
        .invoke(cfg().fee(Base(200)).resources(cpu()).operation(invoke()))
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (20_000, 200, 20_200, 1024, 2000))
}

#[tokio::test]
async fn ordinary_inclusion_without_policy() {
    let rpc = ordinary();
    rpc.client()
        .invoke(cfg().fee(Inclusion(300)).operation(invoke()))
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (20_000, 300, 20_300, 1024, 1000))
}

#[tokio::test]
async fn ordinary_inclusion_empty_policy() {
    let rpc = ordinary();
    rpc.client()
        .invoke(
            cfg()
                .fee(Inclusion(300))
                .resources(Default::default())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (20_000, 300, 20_300, 1024, 1000))
}

#[tokio::test]
async fn ordinary_inclusion_fixed() {
    let rpc = ordinary();
    rpc.client()
        .invoke(
            cfg()
                .fee(Inclusion(300))
                .resources(fixed())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (35_000, 300, 35_300, 1024, 1000))
}

#[tokio::test]
async fn ordinary_inclusion_padding() {
    let rpc = ordinary();
    rpc.client()
        .invoke(
            cfg()
                .fee(Inclusion(300))
                .resources(padding(5_000))
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (25_000, 300, 25_300, 1024, 1000))
}

#[tokio::test]
async fn ordinary_inclusion_percent() {
    let rpc = ordinary();
    rpc.client()
        .invoke(
            cfg()
                .fee(Inclusion(300))
                .resources(ten_percent())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (22_000, 300, 22_300, 1024, 1000))
}

#[tokio::test]
async fn ordinary_inclusion_writes() {
    let rpc = ordinary();
    rpc.client()
        .invoke(
            cfg()
                .fee(Inclusion(300))
                .resources(writes())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (20_000, 300, 20_300, 1034, 1000))
}

#[tokio::test]
async fn ordinary_inclusion_cpu() {
    let rpc = ordinary();
    rpc.client()
        .invoke(
            cfg()
                .fee(Inclusion(300))
                .resources(cpu())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (20_000, 300, 20_300, 1024, 2000))
}

#[tokio::test]
async fn ordinary_cap_without_policy() {
    let rpc = ordinary();
    rpc.client()
        .invoke(cfg().fee(Max(50_000)).operation(invoke()))
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (20_000, 30_000, 50_000, 1024, 1000))
}

#[tokio::test]
async fn ordinary_cap_empty_policy() {
    let rpc = ordinary();
    rpc.client()
        .invoke(
            cfg()
                .fee(Max(50_000))
                .resources(Default::default())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (20_000, 30_000, 50_000, 1024, 1000))
}

#[tokio::test]
async fn ordinary_cap_fixed() {
    let rpc = ordinary();
    rpc.client()
        .invoke(
            cfg()
                .fee(Max(50_000))
                .resources(fixed())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (35_000, 15_000, 50_000, 1024, 1000))
}

#[tokio::test]
async fn ordinary_cap_padding() {
    let rpc = ordinary();
    rpc.client()
        .invoke(
            cfg()
                .fee(Max(50_000))
                .resources(padding(5_000))
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (25_000, 25_000, 50_000, 1024, 1000))
}

#[tokio::test]
async fn ordinary_cap_percent() {
    let rpc = ordinary();
    rpc.client()
        .invoke(
            cfg()
                .fee(Max(50_000))
                .resources(ten_percent())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (22_000, 28_000, 50_000, 1024, 1000))
}

#[tokio::test]
async fn ordinary_cap_writes() {
    let rpc = ordinary();
    rpc.client()
        .invoke(
            cfg()
                .fee(Max(50_000))
                .resources(writes())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (20_000, 30_000, 50_000, 1034, 1000))
}

#[tokio::test]
async fn ordinary_cap_cpu() {
    let rpc = ordinary();
    rpc.client()
        .invoke(cfg().fee(Max(50_000)).resources(cpu()).operation(invoke()))
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 2)), (20_000, 30_000, 50_000, 1024, 2000))
}

#[tokio::test]
async fn enforcing_string_without_policy() {
    let rpc = enforcing();
    rpc.client()
        .invoke(delegated().fee(legacy()).operation(invoke()))
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (30_000, 100, 30_100, 1024, 1000))
}

#[tokio::test]
async fn enforcing_string_empty_policy() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(legacy())
                .resources(Default::default())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (30_000, 100, 30_100, 1024, 1000))
}

#[tokio::test]
async fn enforcing_string_fixed() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(legacy())
                .resources(fixed())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (35_000, 100, 35_100, 1024, 1000))
}

#[tokio::test]
async fn enforcing_string_padding() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(legacy())
                .resources(padding(5000))
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (35_000, 100, 35_100, 1024, 1000))
}

#[tokio::test]
async fn enforcing_string_percent() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(legacy())
                .resources(ten_percent())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (33_000, 100, 33_100, 1024, 1000))
}

#[tokio::test]
async fn enforcing_string_writes() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(legacy())
                .resources(writes())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (30_000, 100, 30_100, 1034, 1000))
}

#[tokio::test]
async fn enforcing_string_cpu() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(legacy())
                .resources(cpu())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (30_000, 100, 30_100, 1024, 2000))
}

#[tokio::test]
async fn enforcing_base_without_policy() {
    let rpc = enforcing();
    rpc.client()
        .invoke(delegated().fee(Base(200)).operation(invoke()))
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (30_000, 200, 30_200, 1024, 1000))
}

#[tokio::test]
async fn enforcing_base_empty_policy() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Base(200))
                .resources(Default::default())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (30_000, 200, 30_200, 1024, 1000))
}

#[tokio::test]
async fn enforcing_base_fixed() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Base(200))
                .resources(fixed())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (35_000, 200, 35_200, 1024, 1000))
}

#[tokio::test]
async fn enforcing_base_padding() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Base(200))
                .resources(padding(5000))
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (35_000, 200, 35_200, 1024, 1000))
}

#[tokio::test]
async fn enforcing_base_percent() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Base(200))
                .resources(ten_percent())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (33_000, 200, 33_200, 1024, 1000))
}

#[tokio::test]
async fn enforcing_base_writes() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Base(200))
                .resources(writes())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (30_000, 200, 30_200, 1034, 1000))
}

#[tokio::test]
async fn enforcing_base_cpu() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Base(200))
                .resources(cpu())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (30_000, 200, 30_200, 1024, 2000))
}

#[tokio::test]
async fn enforcing_inclusion_without_policy() {
    let rpc = enforcing();
    rpc.client()
        .invoke(delegated().fee(Inclusion(300)).operation(invoke()))
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (30_000, 300, 30_300, 1024, 1000))
}

#[tokio::test]
async fn enforcing_inclusion_empty_policy() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Inclusion(300))
                .resources(Default::default())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (30_000, 300, 30_300, 1024, 1000))
}

#[tokio::test]
async fn enforcing_inclusion_fixed() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Inclusion(300))
                .resources(fixed())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (35_000, 300, 35_300, 1024, 1000))
}

#[tokio::test]
async fn enforcing_inclusion_padding() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Inclusion(300))
                .resources(padding(5000))
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (35_000, 300, 35_300, 1024, 1000))
}

#[tokio::test]
async fn enforcing_inclusion_percent() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Inclusion(300))
                .resources(ten_percent())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (33_000, 300, 33_300, 1024, 1000))
}

#[tokio::test]
async fn enforcing_inclusion_writes() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Inclusion(300))
                .resources(writes())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (30_000, 300, 30_300, 1034, 1000))
}

#[tokio::test]
async fn enforcing_inclusion_cpu() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Inclusion(300))
                .resources(cpu())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (30_000, 300, 30_300, 1024, 2000))
}

#[tokio::test]
async fn enforcing_cap_without_policy() {
    let rpc = enforcing();
    rpc.client()
        .invoke(delegated().fee(Max(50_000)).operation(invoke()))
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (30_000, 20_000, 50_000, 1024, 1000))
}

#[tokio::test]
async fn enforcing_cap_empty_policy() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Max(50_000))
                .resources(Default::default())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (30_000, 20_000, 50_000, 1024, 1000))
}

#[tokio::test]
async fn enforcing_cap_fixed() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Max(50_000))
                .resources(fixed())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (35_000, 15_000, 50_000, 1024, 1000))
}

#[tokio::test]
async fn enforcing_cap_padding() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Max(50_000))
                .resources(padding(5000))
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (35_000, 15_000, 50_000, 1024, 1000))
}

#[tokio::test]
async fn enforcing_cap_percent() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Max(50_000))
                .resources(ten_percent())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (33_000, 17_000, 50_000, 1024, 1000))
}

#[tokio::test]
async fn enforcing_cap_writes() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Max(50_000))
                .resources(writes())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (30_000, 20_000, 50_000, 1034, 1000))
}

#[tokio::test]
async fn enforcing_cap_cpu() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Max(50_000))
                .resources(cpu())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (30_000, 20_000, 50_000, 1024, 2000))
}

#[tokio::test]
async fn accepts_exact_cap_for_fixed_fee() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Max(35_100))
                .resources(fixed())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (35_000, 100, 35_100, 1024, 1000))
}

#[tokio::test]
async fn rejects_short_cap_for_fixed_fee() {
    let rpc = enforcing();
    let err = rpc
        .client()
        .invoke(
            delegated()
                .fee(Max(35_099))
                .resources(fixed())
                .operation(invoke()),
        )
        .await
        .unwrap_err();
    assert!(err.is(ASM_013));
    assert_eq!(rpc.called().len(), 3)
}

#[tokio::test]
async fn accepts_exact_cap_for_padding() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Max(35_100))
                .resources(padding(5000))
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (35_000, 100, 35_100, 1024, 1000))
}

#[tokio::test]
async fn rejects_short_cap_for_padding() {
    let rpc = enforcing();
    let err = rpc
        .client()
        .invoke(
            delegated()
                .fee(Max(35_099))
                .resources(padding(5000))
                .operation(invoke()),
        )
        .await
        .unwrap_err();
    assert!(err.is(ASM_013));
    assert_eq!(rpc.called().len(), 3)
}

#[tokio::test]
async fn accepts_exact_cap_for_percent() {
    let rpc = enforcing();
    rpc.client()
        .invoke(
            delegated()
                .fee(Max(33_100))
                .resources(ten_percent())
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (33_000, 100, 33_100, 1024, 1000))
}

#[tokio::test]
async fn rejects_short_cap_for_percent() {
    let rpc = enforcing();
    let err = rpc
        .client()
        .invoke(
            delegated()
                .fee(Max(33_099))
                .resources(ten_percent())
                .operation(invoke()),
        )
        .await
        .unwrap_err();
    assert!(err.is(ASM_013));
    assert_eq!(rpc.called().len(), 3)
}

#[tokio::test]
async fn total_cap_does_not_discount_the_resource_floor() {
    let rpc = enforcing();
    let err = rpc
        .client()
        .invoke(
            delegated()
                .fee(Max(50_000))
                .resources(TransactionResources {
                    resource_fee: Override(29_999),
                    ..Default::default()
                })
                .operation(invoke()),
        )
        .await
        .unwrap_err();
    assert!(err.is(RES_002));
    assert_eq!(rpc.called().len(), 3)
}

#[tokio::test]
async fn max_resource_fee_overflows_when_including() {
    let rpc = enforcing();
    let err = rpc
        .client()
        .invoke(
            delegated()
                .fee(legacy())
                .resources(TransactionResources {
                    resource_fee: Override(u32::MAX.into()),
                    ..Default::default()
                })
                .operation(invoke()),
        )
        .await
        .unwrap_err();
    assert!(err.is(ASM_014));
    assert_eq!(rpc.called().len(), 3)
}

#[test]
fn reassembly_does_not_double_charge() {
    let assembly = Assembly {
        resources: Some(padding(5000)),
        data: Some(recommendation(30000)),
        ..Default::default()
    };
    let once = assembly.assemble(&tx()).unwrap();
    let twice = assembly.assemble(&once).unwrap();
    assert_eq!(cost(&once), (35_000, 100, 35_100, 1024, 1000));
    assert_eq!(twice, once)
}
fn settings() -> NetworkResourceSettings {
    NetworkResourceSettings {
        network_passphrase: TESTNET.into(),
        protocol_version: 27,
        latest_ledger: 100,
        limits: ResourceLimits {
            instructions: 100_000_000,
            disk_read_bytes: 100_000,
            write_bytes: 100_000,
            memory_bytes: 40_000_000,
            footprint_entries: 100,
        },
        fees: FeeRates {
            per_instruction_increment: 100,
            per_disk_read_kb: 10,
            per_write_kb: 1000,
        },
    }
}
fn quote() -> ResourcePaddingRequest {
    ResourcePaddingRequest {
        write_bytes: Amount(10),
        refundable_fee: Amount(5000),
        ..Default::default()
    }
}

#[tokio::test]
async fn calculated_padding_with_decimal_input() {
    let rpc = enforcing();
    let final_data = recommendation(30000);
    let policy = calculate_resource_padding(Some(&final_data), 100, &settings(), quote())
        .unwrap()
        .padding;
    assert_eq!(policy.resource_fee, Pad(Amount(5010)));
    rpc.client()
        .invoke(
            delegated()
                .fee(legacy())
                .resources(policy)
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (35_010, 100, 35_110, 1034, 1000));
    assert_eq!(final_data.resource_fee, 30_000)
}

#[tokio::test]
async fn calculated_padding_with_base() {
    let rpc = enforcing();
    let final_data = recommendation(30000);
    let policy = calculate_resource_padding(Some(&final_data), 100, &settings(), quote())
        .unwrap()
        .padding;
    assert_eq!(policy.resource_fee, Pad(Amount(5010)));
    rpc.client()
        .invoke(
            delegated()
                .fee(Base(200))
                .resources(policy)
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (35_010, 200, 35_210, 1034, 1000));
    assert_eq!(final_data.resource_fee, 30_000)
}

#[tokio::test]
async fn calculated_padding_with_inclusion() {
    let rpc = enforcing();
    let final_data = recommendation(30000);
    let policy = calculate_resource_padding(Some(&final_data), 100, &settings(), quote())
        .unwrap()
        .padding;
    assert_eq!(policy.resource_fee, Pad(Amount(5010)));
    rpc.client()
        .invoke(
            delegated()
                .fee(Inclusion(300))
                .resources(policy)
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (35_010, 300, 35_310, 1034, 1000));
    assert_eq!(final_data.resource_fee, 30_000)
}

#[tokio::test]
async fn calculated_padding_with_cap() {
    let rpc = enforcing();
    let final_data = recommendation(30000);
    let policy = calculate_resource_padding(Some(&final_data), 100, &settings(), quote())
        .unwrap()
        .padding;
    assert_eq!(policy.resource_fee, Pad(Amount(5010)));
    rpc.client()
        .invoke(
            delegated()
                .fee(Max(50000))
                .resources(policy)
                .operation(invoke()),
        )
        .await
        .unwrap();
    assert_eq!(cost(&sent(&rpc, 3)), (35_010, 14990, 50_000, 1034, 1000));
    assert_eq!(final_data.resource_fee, 30_000)
}
