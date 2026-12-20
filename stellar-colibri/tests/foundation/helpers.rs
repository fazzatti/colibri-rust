use serde_json::{Value, json};
use stellar_colibri::{error::codes::*, helpers::*};

#[test]
fn preserves_byte_slice() {
    assert_eq!(normalize_binary_data(&[0u8, 255, 33][..]), [0, 255, 33]);
}

#[test]
fn preserves_owned_buffer() {
    assert_eq!(normalize_binary_data(vec![0, 1, 2]), [0, 1, 2]);
}

#[test]
fn respects_offsets() {
    let bytes = [0u8, 1, 2, 3, 4];
    assert_eq!(normalize_binary_data(&bytes[1..4]), [1, 2, 3]);
}

#[test]
fn accepts_boxed_view() {
    let bytes: Box<[u8]> = Box::new([2, 1]);
    assert_eq!(normalize_binary_data(bytes.as_ref()), [2, 1]);
}

#[test]
fn creates_defensive_copy() {
    let mut src = [3u8, 4];
    let bytes = normalize_binary_data(src.as_slice());
    src[1] = 9;
    assert_ne!(bytes, src);
}

#[test]
fn mutations_do_not_affect_input() {
    let src = vec![10u8, 20];
    let mut bytes = normalize_binary_data(&src);
    bytes[0] = 0;
    assert_eq!(src[0], 10);
}

#[test]
fn true_is_boolean() {
    assert!(json!(true).is_boolean());
}

#[test]
fn false_is_boolean() {
    assert!(json!(false).is_boolean());
}

#[test]
fn non_booleans_fail_strict_check() {
    assert!(!json!(1).is_boolean());
    assert!(!json!("true").is_boolean());
}

#[test]
fn truthy_values_are_accepted() {
    require(is_truthy(&json!([])), "empty list").unwrap();
    require(is_truthy(&json!({})), "empty object").unwrap();
    require(is_truthy(&json!(true)), "flag").unwrap();
    require(is_truthy(&json!(1)), "item").unwrap();
    require(is_truthy(&json!("yes")), "name").unwrap();
}

#[test]
fn falsy_values_are_rejected() {
    assert!(
        require(is_truthy(&Value::Null), "item")
            .unwrap_err()
            .is(HLP_BOOL_00)
    );
    assert!(!is_truthy(&json!(false)));
    assert!(!is_truthy(&json!(0)));
    assert!(!is_truthy(&json!("")));
}

#[test]
fn includes_subject() {
    assert!(
        require(false, "trustline")
            .unwrap_err()
            .message
            .contains("trustline")
    );
}

#[test]
fn valid_length() {
    let b = BoundedArray::<_, 1, 4>::try_from(vec![1, 2]).unwrap();
    assert_eq!(b.len(), 2);
}

#[test]
fn fixed_length() {
    let b = BoundedArray::<_, 2, 2>::try_from(vec![1, 2]).unwrap();
    assert_eq!(b.len(), 2);
}

#[test]
fn optional_empty() {
    assert!(
        BoundedArray::<u8, 0, 1>::try_from(vec![])
            .unwrap()
            .is_empty()
    );
}

#[test]
fn supports_tuples() {
    let b = BoundedArray::<_, 1, 2>::try_from(vec![("a", 1)]).unwrap();
    assert_eq!(b[0].1, 1);
}

#[test]
fn retains_slice_methods() {
    let mut b = BoundedArray::<_, 2, 3>::try_from(vec![2, 1]).unwrap();
    b.sort();
    assert_eq!(b[0], 1);
}

#[test]
fn dynamic_in_bounds() {
    assert!(is_bounded(&[2, 3], 1, 3));
}

#[test]
fn dynamic_at_min() {
    assert!(is_bounded(&[1], 1, 3));
}

#[test]
fn dynamic_at_max() {
    assert!(is_bounded(&[1, 2], 1, 2));
}

#[test]
fn dynamic_fixed_length() {
    assert!(is_bounded(&[1, 2], 2, 2));
}

#[test]
fn dynamic_empty() {
    assert!(is_bounded(&[] as &[u8], 0, 1));
}

#[test]
fn different_element_types() {
    assert!(is_bounded(&["a", "b"], 0, 2));
}

#[test]
fn narrows_external_input() {
    let input = json!([1, 2]);
    validate_array(&input, &json!(1), &json!(2)).unwrap();
    assert_eq!(input.as_array().unwrap()[1], 2);
}

#[test]
fn disallows_empty() {
    assert!(!is_bounded(&[] as &[u8], 1, 2));
}

#[test]
fn below_bound() {
    assert!(!is_bounded(&[1], 2, 4));
}

#[test]
fn above_bound() {
    assert!(!is_bounded(&[1, 2, 3], 1, 2));
}

#[test]
fn negative_minimum() {
    assert!(validate_array(&json!([]), &json!(-1), &json!(1)).is_err());
}

#[test]
fn reversed_bounds() {
    assert!(!is_bounded(&[1], 2, 1));
}

#[test]
fn fractional_min() {
    assert!(validate_array(&json!(["a"]), &json!(0.5), &json!(1)).is_err());
}

#[test]
fn fractional_max() {
    assert!(validate_array(&json!(["a"]), &json!(0), &json!(1.5)).is_err());
}

#[test]
fn nan_is_not_a_bound() {
    assert!(validate_array(&json!([]), &json!(f64::NAN), &json!(0)).is_err());
}

#[test]
fn infinity_is_not_a_bound() {
    assert!(validate_array(&json!([]), &json!(0), &json!(f64::INFINITY)).is_err());
}

#[test]
fn preserves_owned_allocation() {
    let v = vec![5];
    let ptr = v.as_ptr();
    let b = BoundedArray::<_, 0, 2>::try_from(v).unwrap();
    let original = b.into_inner();
    assert_eq!(original.as_ptr(), ptr);
}

#[test]
fn valid_boundaries() {
    assert!(BoundedArray::<_, 1, 2>::try_from(vec![1]).is_ok());
    assert!(BoundedArray::<_, 1, 2>::try_from(vec![1, 2]).is_ok());
}

#[test]
fn fixed_cardinality() {
    assert_eq!(
        BoundedArray::<_, 1, 1>::try_from(vec![true])
            .unwrap()
            .first(),
        Some(&true)
    );
}

#[test]
fn empty_returns_input() {
    assert_eq!(
        BoundedArray::<u8, 0, 0>::try_from(vec![])
            .unwrap()
            .into_inner(),
        Vec::<u8>::new()
    );
}

#[test]
fn retains_iterator_behavior() {
    assert_eq!(
        BoundedArray::<i32, 1, 5>::try_from(vec![3, 2])
            .unwrap()
            .iter()
            .sum::<i32>(),
        5
    );
}

#[test]
fn empty_rejected() {
    assert!(
        BoundedArray::<u8, 1, 3>::try_from(vec![])
            .unwrap_err()
            .is(HLP_BND_01)
    );
}

#[test]
fn below_minimum_includes_length() {
    assert_eq!(
        BoundedArray::<_, 2, 3>::try_from(vec![1])
            .unwrap_err()
            .data()
            .unwrap()["length"],
        1
    );
}

#[test]
fn above_maximum_includes_bounds() {
    assert_eq!(
        BoundedArray::<_, 1, 2>::try_from(vec![1, 2, 3])
            .unwrap_err()
            .data()
            .unwrap()["max"],
        2
    );
}

#[test]
fn invalid_bound_order_rejected() {
    assert!(BoundedArray::<_, 2, 1>::try_from(vec![1]).is_err());
}

#[test]
fn negative_minimum_returns_typed_error() {
    assert!(
        validate_array(&json!([]), &json!(-1), &json!(2))
            .unwrap_err()
            .is(HLP_BND_01)
    );
}

#[test]
fn external_nonarray_rejected() {
    assert!(validate_array(&json!(1), &json!(0), &json!(2)).is_err());
}

#[test]
fn external_out_of_bounds() {
    assert!(validate_array(&json!([1]), &json!(2), &json!(3)).is_err());
}

#[test]
fn string_guard() {
    assert!(json!("").is_string());
}

#[test]
fn nonstring_guard() {
    assert!(!Value::Null.is_string());
}

#[test]
fn nonblank() {
    assert!(is_non_blank(&json!(" x ")));
}

#[test]
fn whitespace_fails() {
    assert!(!is_non_blank(&json!(" \t")));
}

#[test]
fn nonstring_fails() {
    assert!(!is_non_blank(&json!(0)));
}

#[test]
fn removes_nonprintable() {
    assert_eq!(drop_non_printable("\u{1}A🪿ß\nB\u{7f}"), "AB");
}

#[test]
fn preserves_ascii() {
    assert_eq!(drop_non_printable(" ~abc"), " ~abc");
}

#[test]
fn invalid_raw_value_cannot_be_printable() {
    assert!(
        require(json!(false).is_string(), "dropNonPrintable")
            .unwrap_err()
            .is(HLP_BOOL_00)
    );
}

#[test]
fn accepts_nonblank_string() {
    assert_eq!(non_blank(" A ", "subject").unwrap(), " A ");
}

#[test]
fn blank_fails() {
    assert!(non_blank("\n ", "subject").unwrap_err().is(HLP_STR_00));
}

#[test]
fn non_strings_fail_before_conversion() {
    assert!(non_blank(json!(false).as_str().unwrap_or_default(), "value").is_err());
}

#[test]
fn names_blank_subject() {
    assert!(
        non_blank("", "account")
            .unwrap_err()
            .message
            .contains("account")
    );
}
