use super::*;

#[test]
fn quotes_per_base() {
    assert_eq!(
        StellarPrice::from_amounts("3", "2").unwrap().ratio(),
        (2, 3)
    );
}

#[test]
fn quotes_in_stroops() {
    assert_eq!(
        StellarPrice::from_amounts("0.0000001", "0.0000002")
            .unwrap()
            .ratio(),
        (2, 1)
    );
}

#[test]
fn maximum_amounts_reduce() {
    assert_eq!(
        StellarPrice::from_amounts(Amount::MAX, Amount::MAX)
            .unwrap()
            .ratio(),
        (1, 1)
    );
}

#[test]
fn zero_base() {
    assert!(
        StellarPrice::from_amounts("0", "1")
            .unwrap_err()
            .is(PRCE_005)
    );
}

#[test]
fn zero_quote() {
    assert!(
        StellarPrice::from_amounts("1", "0")
            .unwrap_err()
            .is(PRCE_005)
    );
}

#[test]
fn invalid_base() {
    assert!(StellarPrice::from_amounts("a", "1").is_err());
}

#[test]
fn invalid_quote() {
    assert!(StellarPrice::from_amounts("1", "b").is_err());
}

#[test]
fn denominator_amount_overflow() {
    assert!(
        StellarPrice::from_amounts("2147483648", "1")
            .unwrap_err()
            .is(PRCE_006)
    );
}

#[test]
fn numerator_amount_overflow() {
    assert!(
        StellarPrice::from_amounts("1", "2147483648")
            .unwrap_err()
            .is(PRCE_006)
    );
}

#[test]
fn exact_wide_comparison() {
    let low = StellarPrice::new(i32::MAX - 2, i32::MAX - 1).unwrap();
    let high = StellarPrice::new(i32::MAX - 1, i32::MAX).unwrap();
    assert!(low < high);
    assert!(high > low);
    assert_eq!(
        StellarPrice::new(2, 4).unwrap(),
        StellarPrice::new(1, 2).unwrap()
    );
}

#[test]
fn whole_integer() {
    assert_eq!("2".price().unwrap().ratio(), (2, 1))
}

#[test]
fn decimal_quarter() {
    assert_eq!(StellarPrice::from_decimal("1.25").unwrap().ratio(), (5, 4))
}

#[test]
fn padded_decimal() {
    assert_eq!("0002.5000".price().unwrap().ratio(), (5, 2))
}

#[test]
fn billionth() {
    assert_eq!("0.000000001".price().unwrap().ratio(), (1, 1_000_000_000))
}

#[test]
fn integer_limit() {
    assert_eq!("2147483647".price().unwrap().ratio(), (i32::MAX, 1))
}

#[test]
fn padded_integer_limit() {
    assert_eq!(
        "2147483647.00000000000000000000".price().unwrap().ratio(),
        (i32::MAX, 1)
    )
}

#[test]
fn longest_terminating_fraction() {
    let p = StellarPrice::new(1, 1 << 30).unwrap();
    assert_eq!(p.to_string().price().unwrap().ratio(), (1, 1 << 30))
}

#[test]
fn empty() {
    assert!("".price().unwrap_err().is(PRCE_001))
}

#[test]
fn leading_space() {
    assert!(" 2".price().unwrap_err().is(PRCE_001))
}

#[test]
fn trailing_space() {
    assert!("2 ".price().unwrap_err().is(PRCE_001))
}

#[test]
fn positive_sign() {
    assert!("+2".price().unwrap_err().is(PRCE_001))
}

#[test]
fn negative_sign() {
    assert!("-2".price().unwrap_err().is(PRCE_001))
}

#[test]
fn leading_period() {
    assert!(".2".price().unwrap_err().is(PRCE_001))
}

#[test]
fn trailing_period() {
    assert!("2.".price().unwrap_err().is(PRCE_001))
}

#[test]
fn two_periods() {
    assert!("2.0.0".price().unwrap_err().is(PRCE_001))
}

#[test]
fn exponent() {
    assert!("1e2".price().unwrap_err().is(PRCE_001))
}

#[test]
fn nan() {
    assert!("NaN".price().unwrap_err().is(PRCE_001))
}

#[test]
fn infinity() {
    assert!("Infinity".price().unwrap_err().is(PRCE_001))
}

#[test]
fn zero_decimal() {
    assert!("0".price().unwrap_err().is(PRCE_002))
}

#[test]
fn zero_padding() {
    assert!("000".price().unwrap_err().is(PRCE_002))
}

#[test]
fn zero_with_decimal() {
    assert!("0.000".price().unwrap_err().is(PRCE_002))
}

#[test]
fn numerator_decimal_overflow() {
    assert!("2147483648".price().unwrap_err().is(PRCE_003))
}

#[test]
fn denominator_decimal_overflow() {
    assert!("0.0000000001".price().unwrap_err().is(PRCE_003))
}

#[test]
fn refuses_approximation() {
    assert!("1.2345678913".price().unwrap_err().is(PRCE_003))
}

#[test]
fn excess_integer_digits() {
    assert!(
        "999999999999999999999999999"
            .price()
            .unwrap_err()
            .is(PRCE_003)
    )
}

#[test]
fn excess_fractional_digits() {
    assert!(
        "0.0000000000000000000000000000001"
            .price()
            .unwrap_err()
            .is(PRCE_003)
    )
}

#[test]
fn wide_decimal_parsing_limit() {
    assert!(
        "9999999999.999999999999999999999999999999"
            .price()
            .unwrap_err()
            .is(PRCE_003)
    )
}

#[test]
fn invert_does_not_mutate() {
    let v = "1.25".price().unwrap();
    assert_eq!(v.invert().ratio(), (4, 5));
    assert_eq!(v.numerator(), 5);
    assert_eq!(v.denominator(), 4);
    assert_eq!(v.to_string(), "1.25");
}

#[test]
fn format_integer() {
    assert_eq!(StellarPrice::new(4, 2).unwrap().to_string(), "2")
}

#[test]
fn format_repeating() {
    assert_eq!(StellarPrice::new(2, 6).unwrap().to_string(), "1/3")
}

#[test]
fn format_nine_decimals() {
    assert_eq!(
        StellarPrice::new(1, 1_000_000_000).unwrap().to_string(),
        "0.000000001"
    )
}

#[test]
fn format_eighth() {
    assert_eq!(StellarPrice::new(1, 8).unwrap().to_string(), "0.125")
}

#[test]
fn format_twenty_fifth() {
    assert_eq!(StellarPrice::new(1, 25).unwrap().to_string(), "0.04")
}

#[test]
fn zero_numerator() {
    assert!(StellarPrice::new(0, 1).unwrap_err().is(PRCE_004))
}

#[test]
fn negative_numerator() {
    assert!(StellarPrice::new(-1, 1).unwrap_err().is(PRCE_004))
}

#[test]
fn zero_denominator() {
    assert!(Price { n: 1, d: 0 }.price().unwrap_err().is(PRCE_004))
}

#[test]
fn issued_xlm_is_not_native() {
    let a = issuer().public_key();
    let issued = issued_asset("XLM", a.clone()).unwrap();
    assert_eq!(
        "2".price().unwrap().describe(&issued, &Asset::Native),
        format!("2 XLM (native) per XLM:{a}")
    );
    assert_eq!(
        StellarPrice::new(1, 3)
            .unwrap()
            .describe(&Asset::Native, &issued),
        format!("1/3 XLM:{a} per XLM (native)")
    );
}

#[test]
fn xdr_roundtrip() {
    let price: Price = "1.25".price().unwrap().price().unwrap().into();
    let bytes = wire::encode(&price).unwrap();
    assert_eq!(wire::decode::<Price>(&bytes).unwrap(), Price { n: 5, d: 4 });
}

#[test]
fn domain_errors() {
    assert_eq!(ErrorCode::lookup("PRCE_001"), Some(PRCE_001));
    assert_eq!(PRCE_004.source, "@colibri/core/markets/price");
    assert_ne!(PRCE_002, PRCE_003);
}
