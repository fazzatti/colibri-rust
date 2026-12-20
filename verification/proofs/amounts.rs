use super::kernel::*;

#[kani::proof]
fn stroops_are_strictly_bounded() {
    let amount: i128 = kani::any();
    let result = amount_from_units(amount);
    if (0..(1i128 << 63)).contains(&amount) {
        assert!(
            result.map(i128::from) == Some(amount),
            "nonnegative stroops preserved without narrowing"
        );
    } else {
        assert!(result.is_none(), "out-of-range stroops refused");
    }
}

#[kani::proof]
fn decimal_combination_is_exact() {
    let whole: i64 = kani::any();
    let tail: i64 = kani::any();
    kani::assume(whole >= 0 && (0..10_000_000).contains(&tail));
    let expected = i128::from(whole) * 10_000_000 + i128::from(tail);
    assert!(
        combine_amount(whole, tail) == i64::try_from(expected).ok(),
        "classic amount has no truncation"
    );
}

#[kani::proof]
fn reciprocal_reverses_price_interval() {
    let (a, b, c, d): (i32, i32, i32, i32) = kani::any();
    kani::assume(a > 0 && b > 0 && c > 0 && d > 0);
    let ((m, n), (p, q)) = reciprocal_interval((a, b), (c, d));
    assert!(
        (m, n) == (d, c) && (p, q) == (b, a),
        "inverted range swaps endpoints"
    );
    assert!(
        reciprocal_interval((m, n), (p, q)) == ((a, b), (c, d)),
        "double inversion restores limits"
    );
    // Order preservation follows by commutativity, proved over all
    // positive integers by Prices.InvertingAnInterval in Dafny.
}

#[kani::proof]
fn price_order_uses_widened_products() {
    let (a, b, c, d): (i32, i32, i32, i32) = kani::any();
    kani::assume(a > 0 && b > 0 && c > 0 && d > 0);
    let left = i128::from(a) * i128::from(d);
    let right = i128::from(c) * i128::from(b);
    assert!(
        compare_price(a, b, c, d) == left.cmp(&right),
        "price comparison agrees with wide rational order"
    );
}
