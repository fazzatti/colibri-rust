use super::*;

#[test]
fn exact_fraction_and_unchanged_original() {
    let original = data();
    let before = wire::base64(&original).unwrap();
    let config=TransactionResources::from_json(&json!({"override":{"instructions":12000000},"padding":{"writeBytes":{"percent":0.5},"resourceFee":{"amount":"5000"}}})).unwrap();
    let adjusted = apply_resource_config(Some(&original), &config).unwrap();
    assert_eq!(adjusted.resources.instructions, 12_000_000);
    assert_eq!(adjusted.resources.disk_read_bytes, 1025);
    assert_eq!(adjusted.resources.write_bytes, 1625);
    assert_eq!(adjusted.resource_fee, 34390);
    assert_eq!(wire::base64(&original).unwrap(), before);
}

#[test]
fn tiny_percent_and_fixed_addition() {
    let original = data();
    let config=TransactionResources::from_json(&json!({"padding":{"writeBytes":{"amount":10},"diskReadBytes":{"percent":0},"instructions":{"percent":1e-7},"resourceFee":{"percent":10}}})).unwrap();
    let result = config.apply(&original).unwrap();
    assert_eq!(result.resources.instructions, 10002);
    assert_eq!(result.resources.write_bytes, 1626);
    assert_eq!(result.resources.disk_read_bytes, 1025);
    assert_eq!(result.resource_fee, 32329);
}

#[test]
fn exact_percentage_boundary() {
    assert_eq!(Percent(0.01).amount(10_000, "units").unwrap(), 1);
    assert_eq!(Percent(0.01).amount(10_001, "units").unwrap(), 2);
    assert_eq!(Percent(1000.0).amount(7, "units").unwrap(), 70);
}

#[test]
fn scientific_percentage_against_zero() {
    assert_eq!(Percent(1e21).amount(0, "units").unwrap(), 0);
}

#[test]
fn override_resource_fee_as_string() {
    let r = TransactionResources::from_json(&json!({"override":{"resourceFee":"30000"}}))
        .unwrap()
        .apply(&data())
        .unwrap();
    assert_eq!(r.resource_fee, 30000);
}

#[test]
fn below_recommendation_has_context() {
    let mut simulation = data();
    simulation.resources.instructions = 13_000_000;
    let error = TransactionResources {
        instructions: Override(12_000_000),
        ..Default::default()
    }
    .apply(&simulation)
    .unwrap_err();
    assert!(error.is(RES_002));
    assert_eq!(
        error.meta.as_ref().unwrap()["data"],
        json!({"resource":"instructions","configured":"12000000","recommended":"13000000"})
    );
}

#[test]
fn cannot_override_and_pad_same_field() {
    let err = TransactionResources::from_json(
        &json!({"override":{"instructions":20000},"padding":{"instructions":{"amount":10}}}),
    )
    .unwrap_err();
    assert!(err.is(RES_001));
}

#[test]
fn rejects_unknown_config_key() {
    assert!(
        TransactionResources::from_json(&json!({"other":1}))
            .unwrap_err()
            .is(RES_001)
    );
}

#[test]
fn rejects_null_padding() {
    assert!(
        TransactionResources::from_json(&json!({"padding":null}))
            .unwrap_err()
            .is(RES_001)
    );
}

#[test]
fn rejects_invalid_overrides_shape() {
    assert!(
        TransactionResources::from_json(&json!({"override":[]}))
            .unwrap_err()
            .is(RES_001)
    );
}

#[test]
fn rejects_unknown_adjustment_fields() {
    let err = TransactionResources::from_json(
        &json!({"padding":{"writeBytes":{"amount":1,"typo":true}}}),
    )
    .unwrap_err();
    assert!(err.is(RES_001));
}

#[test]
fn rejects_parallel_percent_and_amount() {
    let err = TransactionResources::from_json(
        &json!({"padding":{"instructions":{"amount":1,"percent":10}}}),
    )
    .unwrap_err();
    assert!(err.is(RES_001));
}

#[test]
fn rejects_string_percentage() {
    let err =
        TransactionResources::from_json(&json!({"padding":{"diskReadBytes":{"percent":"10"}}}))
            .unwrap_err();
    assert!(err.is(RES_001));
}

#[test]
fn rejects_fractional_units() {
    assert!(
        TransactionResources::from_json(&json!({"override":{"writeBytes":1.5}}))
            .unwrap_err()
            .is(RES_001)
    );
}

#[test]
fn rejects_negative_json_percent() {
    assert!(
        TransactionResources::from_json(&json!({"padding":{"instructions":{"percent":-1}}}))
            .unwrap_err()
            .is(RES_001)
    );
}

#[test]
fn rejects_infinite_percentage() {
    assert!(
        Pad(Percent(f64::INFINITY))
            .resolve(7, "test")
            .unwrap_err()
            .is(RES_001)
    );
}

#[test]
fn rejects_negative_percentage() {
    assert!(
        Pad(Percent(-0.25))
            .resolve(7, "test")
            .unwrap_err()
            .is(RES_001)
    );
}

#[test]
fn rejects_json_precision_loss() {
    assert!(
        TransactionResources::from_json(&json!({"override":{"instructions":9007199254740992_u64}}))
            .unwrap_err()
            .is(RES_001)
    );
}

#[test]
fn rejects_nonnumeric_fee() {
    assert!(
        TransactionResources::from_json(&json!({"override":{"resourceFee":"1e5"}}))
            .unwrap_err()
            .is(RES_001)
    );
}

#[test]
fn rejects_unquoted_fee() {
    assert!(
        TransactionResources::from_json(&json!({"override":{"resourceFee":3}}))
            .unwrap_err()
            .is(RES_001)
    );
}

#[test]
fn rejects_missing_simulation() {
    assert!(
        apply_resource_config(None, &Default::default())
            .unwrap_err()
            .is(RES_004)
    );
}

#[test]
fn rejects_reduced_fee() {
    let config = TransactionResources {
        resource_fee: Override(1),
        ..Default::default()
    };
    assert!(config.apply(&data()).unwrap_err().is(RES_002));
}

#[test]
fn rejects_reduced_read_budget() {
    let config = TransactionResources {
        disk_read_bytes: Override(7),
        ..Default::default()
    };
    assert!(config.apply(&data()).unwrap_err().is(RES_002));
}

#[test]
fn rejects_huge_percentage() {
    let config = TransactionResources {
        write_bytes: Pad(Percent(1e21)),
        ..Default::default()
    };
    assert!(config.apply(&data()).unwrap_err().is(RES_003));
}

#[test]
fn rejects_override_beyond_u32() {
    let config = TransactionResources {
        resource_fee: Override(4294967296),
        ..Default::default()
    };
    assert!(config.apply(&data()).unwrap_err().is(RES_003));
}

#[test]
fn wide_padding_cannot_wrap() {
    let err = Pad(Amount(u64::MAX)).resolve(1, "field").unwrap_err();
    assert!(err.is(RES_003));
    assert_eq!(
        err.meta.as_ref().unwrap()["data"]["requested"],
        "18446744073709551616"
    );
}

#[test]
fn rejects_negative_simulated_fee() {
    let mut sim = data();
    sim.resource_fee = -1;
    assert!(
        TransactionResources::default()
            .apply(&sim)
            .unwrap_err()
            .is(RES_001)
    );
}

#[test]
fn rejects_excess_simulated_fee() {
    let mut sim = data();
    sim.resource_fee = i64::MAX;
    assert!(
        TransactionResources::default()
            .apply(&sim)
            .unwrap_err()
            .is(RES_003)
    );
}
#[test]
fn percentage_with_significant_fraction() {
    assert_eq!(Percent(12.5).amount(16, "units").unwrap(), 2);
}
