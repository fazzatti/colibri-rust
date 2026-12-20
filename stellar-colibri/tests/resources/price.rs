use super::*;

#[test]
fn prices_rounded_totals_once() {
    let input=ResourcePaddingRequest::from_json(&json!({"instructions":{"percent":10},"writeBytes":{"amount":10},"refundableFee":{"amount":"5000"}})).unwrap();
    let quote = calculate_resource_padding(Some(&data()), 100, &settings(), input).unwrap();
    assert_eq!(
        quote.padding,
        TransactionResources {
            instructions: Pad(Amount(1001)),
            disk_read_bytes: Pad(Amount(0)),
            write_bytes: Pad(Amount(10)),
            resource_fee: Pad(Amount(5019))
        }
    );
    assert_eq!(
        quote.breakdown,
        FeeBreakdown {
            non_refundable_fee: 19,
            refundable_fee: 5000,
            resource_fee: 5019
        }
    );
    assert_eq!(quote.simulation_data_xdr, wire::base64(&data()).unwrap());
    assert_eq!(
        (
            quote.simulation_ledger,
            quote.settings_ledger,
            quote.protocol_version
        ),
        (100, 102, 27)
    );
    assert_eq!(quote.network_passphrase, TESTNET);
    assert_eq!(quote.padding.apply(&data()).unwrap().resource_fee, 34409);
}

#[test]
fn marginal_byte_has_zero_cost() {
    let mut network = settings();
    network.fees.per_write_kb = 1;
    let sim = SorobanTransactionData {
        resource_fee: 1,
        resources: SorobanResources {
            write_bytes: 1023,
            ..Default::default()
        },
        ..Default::default()
    };
    let quote = calculate_resource_padding(
        Some(&sim),
        100,
        &network,
        ResourcePaddingRequest {
            write_bytes: Amount(1),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(quote.breakdown.resource_fee, 0);
}

#[test]
fn refundable_percentage_uses_simulated_fee() {
    let input = ResourcePaddingRequest {
        refundable_fee: Percent(10.0),
        disk_read_bytes: Amount(1024),
        ..Default::default()
    };
    let quote = calculate_resource_padding(Some(&data()), 100, &settings(), input).unwrap();
    assert_eq!(
        quote.breakdown,
        FeeBreakdown {
            non_refundable_fee: 10,
            refundable_fee: 2939,
            resource_fee: 2949
        }
    );
}

#[test]
fn write_ceiling() {
    let mut net = settings();
    net.limits.write_bytes = 1000;
    assert!(
        calculate_resource_padding(Some(&data()), 100, &net, Default::default())
            .unwrap_err()
            .is(RES_003)
    );
}

#[test]
fn read_ceiling() {
    let mut net = settings();
    net.limits.disk_read_bytes = 1;
    assert!(
        calculate_resource_padding(Some(&data()), 100, &net, Default::default())
            .unwrap_err()
            .is(RES_003)
    );
}

#[test]
fn instruction_ceiling() {
    let mut net = settings();
    net.limits.instructions = 1;
    assert!(
        calculate_resource_padding(Some(&data()), 100, &net, Default::default())
            .unwrap_err()
            .is(RES_003)
    );
}

#[test]
fn invalid_fee_rate() {
    let mut net = settings();
    net.fees.per_write_kb = 1 << 63;
    assert!(
        calculate_resource_padding(Some(&data()), 100, &net, Default::default())
            .unwrap_err()
            .is(RES_003)
    );
}

#[test]
fn rejects_insufficient_metered_fee() {
    let mut net = settings();
    net.fees.per_write_kb = i64::MAX as u64;
    assert!(
        calculate_resource_padding(Some(&data()), 100, &net, Default::default())
            .unwrap_err()
            .is(RES_002)
    );
}

#[test]
fn missing_quote_input() {
    assert!(
        calculate_resource_padding(None, 100, &settings(), Default::default())
            .unwrap_err()
            .is(RES_004)
    );
}

#[test]
fn extra_refund_overflow() {
    let input = ResourcePaddingRequest {
        refundable_fee: Amount(u32::MAX.into()),
        ..Default::default()
    };
    assert!(
        calculate_resource_padding(Some(&data()), 100, &settings(), input)
            .unwrap_err()
            .is(RES_003)
    );
}

#[test]
fn extra_refund_invalid() {
    let input = ResourcePaddingRequest {
        refundable_fee: Percent(-1.0),
        ..Default::default()
    };
    assert!(
        calculate_resource_padding(Some(&data()), 100, &settings(), input)
            .unwrap_err()
            .is(RES_001)
    );
}

#[test]
fn invalid_resource_amount() {
    let input = ResourcePaddingRequest {
        instructions: Amount(u64::MAX),
        ..Default::default()
    };
    assert!(
        calculate_resource_padding(Some(&data()), 100, &settings(), input)
            .unwrap_err()
            .is(RES_003)
    );
}

#[test]
fn huge_footprint_fails_encoding() {
    let mut sim = data();
    let mut key = ScVal::Void;
    for _ in 0..50 {
        key = stellar_colibri::values::vector(vec![key]).unwrap();
    }
    sim.resources.footprint.read_only = vec![LedgerKey::ContractData(LedgerKeyContractData {
        key,
        ..Default::default()
    })]
    .try_into()
    .unwrap();
    assert!(
        calculate_resource_padding(Some(&sim), 100, &settings(), Default::default())
            .unwrap_err()
            .is(HLP_XDR_09)
    );
}

#[test]
fn rejects_direct_resource_fee() {
    assert!(
        ResourcePaddingRequest::from_json(&json!({"resourceFee":{"amount":"10"}}))
            .unwrap_err()
            .is(RES_001)
    );
}

#[test]
fn rejects_bad_instruction_request() {
    assert!(
        ResourcePaddingRequest::from_json(&json!({"instructions":{}}))
            .unwrap_err()
            .is(RES_001)
    );
}

#[test]
fn rejects_negative_read_request() {
    assert!(
        ResourcePaddingRequest::from_json(&json!({"diskReadBytes":{"amount":-1}}))
            .unwrap_err()
            .is(RES_001)
    );
}

#[test]
fn rejects_null_write_request() {
    assert!(
        ResourcePaddingRequest::from_json(&json!({"writeBytes":null}))
            .unwrap_err()
            .is(RES_001)
    );
}

#[test]
fn rejects_numeric_refund() {
    assert!(
        ResourcePaddingRequest::from_json(&json!({"refundableFee":{"amount":1}}))
            .unwrap_err()
            .is(RES_001)
    );
}
