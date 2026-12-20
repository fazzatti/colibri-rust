use super::compare::compare_wasm_bytes;

#[kani::proof]
#[kani::unwind(10)]
fn exact_comparison_matches_all_bytes_and_length() {
    // Independent reference, including unequal lengths and empty slices.
    let a: [u8; 8] = kani::any();
    let b: [u8; 8] = kani::any();
    let (x, y): (usize, usize) = kani::any();
    kani::assume(x <= 8 && y <= 8);
    let expected = x == y && (0..x).all(|i| a[i] == b[i]);
    assert!(
        compare_wasm_bytes(&a[..x], &b[..y]) == expected,
        "Wasm comparison requires equal length and every byte"
    );
}

#[kani::proof]
#[kani::unwind(18)]
fn two_differences_cannot_cancel() {
    let source: [u8; 16] = kani::any();
    let mut rebuilt = source;
    let (i, j, delta): (usize, usize, u8) = kani::any();
    kani::assume(i < 16 && j < 16 && i != j && delta != 0);
    rebuilt[i] ^= delta;
    rebuilt[j] ^= delta;
    assert!(
        !compare_wasm_bytes(&source, &rebuilt),
        "two modified bytes never cancel"
    );
}
