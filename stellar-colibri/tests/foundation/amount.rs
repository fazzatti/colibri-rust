use serde_json::json;
use stellar_colibri::amount::*;
use stellar_colibri::error::{ErrorCode, codes::*};

#[test]
fn exact_stroops_at_upper_limit() {
    let max = "922337203685.4775807".parse::<Amount>().unwrap();
    assert_eq!(max, Amount::MAX);
    assert_eq!(max.stroops(), i64::MAX);
    assert_eq!(max.to_string(), "922337203685.4775807");
    assert_eq!(serde_json::from_value::<Amount>(json!(max)).unwrap(), max);
}

#[test]
fn zero_stroops() {
    assert_eq!("0".parse::<Amount>().unwrap(), Amount::ZERO);
    assert_eq!(Amount::ZERO.to_string(), "0");
}

#[test]
fn single_stroop() {
    assert_eq!(Amount::from_stroops(1).unwrap().to_string(), "0.0000001");
}

#[test]
fn strict_amount_drops_zero_precision() {
    assert_eq!(
        "0001.230000000".parse::<Amount>().unwrap().stroops(),
        12300000
    );
    assert_eq!(Amount::from_stroops(12300000).unwrap().to_string(), "1.23");
}

#[test]
fn refuses_signs_in_stellar_asset_amounts() {
    assert!("-1".parse::<Amount>().unwrap_err().is(AMNT_001));
    assert!("+1".parse::<Amount>().unwrap_err().is(AMNT_001));
}

#[test]
fn asset_disallows_exponent() {
    assert!("1e3".parse::<Amount>().unwrap_err().is(AMNT_001));
}

#[test]
fn asset_needs_whole_digits() {
    assert!(".1".parse::<Amount>().unwrap_err().is(AMNT_001));
}

#[test]
fn asset_needs_fraction_after_separator() {
    assert!("1.".parse::<Amount>().unwrap_err().is(AMNT_001));
}

#[test]
fn asset_disallows_whitespace() {
    assert!(" 1".parse::<Amount>().unwrap_err().is(AMNT_001));
}

#[test]
fn asset_requires_numeric_fraction() {
    assert!("1.a".parse::<Amount>().unwrap_err().is(AMNT_001));
}

#[test]
fn excessive_asset_precision() {
    assert!("0.00000001".parse::<Amount>().unwrap_err().is(AMNT_002));
}

#[test]
fn overflowing_asset_sum() {
    assert!(
        "922337203685.4775808"
            .parse::<Amount>()
            .unwrap_err()
            .is(AMNT_003)
    );
}

#[test]
fn overflowing_whole_units() {
    assert!("922337203686".parse::<Amount>().unwrap_err().is(AMNT_003));
}

#[test]
fn oversized_decimal_integer() {
    assert!(
        "9999999999999999999999"
            .parse::<Amount>()
            .unwrap_err()
            .is(AMNT_003)
    );
}

#[test]
fn invalid_asset_units() {
    assert!(Amount::from_stroops(-1).unwrap_err().is(AMNT_004));
    assert!(
        Amount::from_stroops(i64::MAX as i128 + 1)
            .unwrap_err()
            .is(AMNT_004)
    );
}

#[test]
fn accepts_leading_and_trailing_dot() {
    assert_eq!(from_decimals(".5", 6).unwrap(), 500000.into());
    assert_eq!(from_decimals("5.", 6).unwrap(), 5000000.into());
}

#[test]
fn number_and_plus_sign() {
    assert_eq!(from_decimals(1.25, 2).unwrap(), 125.into());
    assert_eq!(from_decimals("+1.25", 2).unwrap(), 125.into());
}

#[test]
fn handles_sign_leading_zeros_and_prescaled_bigint() {
    assert_eq!(from_decimals("-0001.2300", 6).unwrap(), (-1230000).into());
    assert_eq!(from_decimals(BigInt::from(123), 6).unwrap(), 123.into());
}

#[test]
fn truncates_toward_zero() {
    assert_eq!(
        from_decimals_with("1.23456789", 6, ExcessFraction::Truncate).unwrap(),
        1234567.into()
    );
    assert_eq!(
        from_decimals_with("-1.239", 2, ExcessFraction::Truncate).unwrap(),
        (-123).into()
    );
    assert_eq!(
        from_decimals_with("-1e-15", 2, ExcessFraction::Truncate).unwrap(),
        0.into()
    );
}

#[test]
fn scientific_scaling() {
    assert_eq!(from_decimals("1e-6", 6).unwrap(), 1.into());
    assert_eq!(from_decimals("1.23e2", 6).unwrap(), 123000000.into());
    assert_eq!(
        from_decimals("-1E+2", 9).unwrap(),
        BigInt::from(-100000000000_i64)
    );
}

#[test]
fn scientific_split() {
    assert_eq!(from_decimals("12.34e-1", 6).unwrap(), 1234000.into());
}

#[test]
fn excess_fraction_has_code_and_context() {
    let error = from_decimals("1.234", 2).unwrap_err();
    assert_eq!(error.domain, "helpers");
    assert!(error.is(HLP_UNT_04));
    assert_eq!(error.data().unwrap()["fractionDigits"], 3);
}

#[test]
fn scale_cannot_be_negative() {
    assert!(from_decimals("1", -1).unwrap_err().is(HLP_UNT_01));
}

#[test]
fn rejects_empty_text() {
    assert!(from_decimals("  ", 6).unwrap_err().is(HLP_UNT_02));
}

#[test]
fn malformed_digits() {
    assert!(from_decimals("abc", 6).unwrap_err().is(HLP_UNT_03));
    assert!(from_decimals(".", 6).unwrap_err().is(HLP_UNT_03));
    assert!(from_decimals("1..2", 6).unwrap_err().is(HLP_UNT_03));
    assert!(from_decimals("+", 6).unwrap_err().is(HLP_UNT_03));
    assert!(from_decimals("-", 6).unwrap_err().is(HLP_UNT_03));
    assert!(from_decimals("--1", 6).unwrap_err().is(HLP_UNT_03));
    assert!(from_decimals("1-1", 6).unwrap_err().is(HLP_UNT_03));
    assert!(from_decimals("1.2.3", 6).unwrap_err().is(HLP_UNT_03));
}

#[test]
fn rejects_non_finite_numbers() {
    assert!(from_decimals(f64::NAN, 6).unwrap_err().is(HLP_UNT_05));
    assert!(from_decimals(f64::INFINITY, 6).unwrap_err().is(HLP_UNT_05));
}

#[test]
fn invalid_scientific_notation() {
    assert!(from_decimals("1e", 6).unwrap_err().is(HLP_UNT_06));
    assert!(from_decimals("1e+", 6).unwrap_err().is(HLP_UNT_06));
    assert!(from_decimals("e3", 6).unwrap_err().is(HLP_UNT_06));
    assert!(from_decimals("1E-", 6).unwrap_err().is(HLP_UNT_06));
    assert!(from_decimals("1e1.1", 6).unwrap_err().is(HLP_UNT_06));
    assert!(from_decimals("1.2.3e4", 6).unwrap_err().is(HLP_UNT_06));
}

#[test]
fn rejects_overflowing_exponent() {
    assert!(
        from_decimals(format!("1e{}", "9".repeat(4000)), 6)
            .unwrap_err()
            .is(HLP_UNT_07)
    );
}

#[test]
fn bounds_exponent_magnitude() {
    assert!(from_decimals("1e1000001", 0).unwrap_err().is(HLP_UNT_07));
}

#[test]
fn trims_fraction() {
    assert_eq!(to_decimals(1230000, 6).unwrap(), "1.23");
    assert_eq!(to_decimals(-1, 9).unwrap(), "-0.000000001");
}

#[test]
fn sign_and_zero_scale() {
    assert_eq!(to_decimals(-25, 0).unwrap(), "-25");
    assert_eq!(to_decimals(-30, 1).unwrap(), "-3");
}

#[test]
fn cap_retains_zeros() {
    let fixed = FormatOptions {
        max_fraction_digits: Some(3),
        trim_trailing_zeros: false,
    };
    assert_eq!(to_decimals_with(123009, 5, fixed).unwrap(), "1.230");
}

#[test]
fn zero_fraction_limit() {
    assert_eq!(
        to_decimals_with(
            -199,
            2,
            FormatOptions {
                max_fraction_digits: Some(0),
                ..Default::default()
            }
        )
        .unwrap(),
        "-1"
    );
}

#[test]
fn invalid_output_scale() {
    assert!(to_decimals(10, -1).unwrap_err().is(HLP_UNT_01));
}

#[test]
fn invalid_fraction_limit() {
    let err = to_decimals_with(
        1,
        7,
        FormatOptions {
            max_fraction_digits: Some(-1),
            ..Default::default()
        },
    )
    .unwrap_err();
    assert!(err.is(HLP_UNT_08));
}

#[test]
fn exposes_code_lookup() {
    assert_eq!(ErrorCode::lookup("HLP_UNT_04"), Some(HLP_UNT_04));
    assert_eq!(HLP_UNT_04.source, "@colibri/core/helpers/format-units");
}

#[test]
fn preserves_format_failure_details() {
    let e = from_decimals("1e99999999", 1).unwrap_err();
    assert_eq!(e.source, "@colibri/core/helpers/format-units");
    assert_eq!(e.domain, "helpers");
    assert!(e.details.is_some());
    assert_eq!(
        ALL.iter()
            .filter(|r| r.code.starts_with("HLP_UNT_"))
            .count(),
        8
    );
}

#[test]
fn arbitrary_precision_preserves_low_digit() {
    let huge = "340282366920938463463374607431768211456.0000000001";
    let units = from_decimals(huge, 10).unwrap();
    assert_eq!(to_decimals(units, 10).unwrap(), huge);
}
#[test]
fn rejects_floating_json_amount() {
    assert!(serde_json::from_value::<Amount>(json!(0.1)).is_err());
}

#[test]
fn invalid_text_on_owned_input() {
    assert!(from_decimals(String::new(), 0).is_err());
}

#[test]
fn validates_scale_before_prescaled_input() {
    assert!(
        from_decimals(BigInt::from(1), -1)
            .unwrap_err()
            .is(HLP_UNT_01)
    );
}

#[test]
fn invalid_scale_on_output_with_options() {
    assert!(to_decimals_with(10, 1000001, Default::default()).is_err());
}
