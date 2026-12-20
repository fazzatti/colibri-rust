use super::*;

#[test]
fn small_size() {
    let e = icon()
        .to_svg(&IdenticonOptions {
            size: 6,
            ..Default::default()
        })
        .unwrap_err();
    assert!(e.is(IDICON_003));
    assert_eq!(e.name, "IdenticonError IDICON_003");
    assert_eq!(e.data().unwrap()["size"], 6)
}

#[test]
fn large_size() {
    assert!(
        icon()
            .to_png(&IdenticonOptions {
                size: 4097,
                ..Default::default()
            })
            .unwrap_err()
            .is(IDICON_003)
    )
}

#[test]
fn fractional_size() {
    assert!(
        IdenticonOptions::try_from(&json!({"size":1.5}))
            .unwrap_err()
            .is(IDICON_003)
    )
}

#[test]
fn string_size() {
    assert!(
        IdenticonOptions::try_from(&json!({"size":"210"}))
            .unwrap_err()
            .is(IDICON_003)
    )
}

#[test]
fn null_size() {
    assert!(
        IdenticonOptions::try_from(&json!({"size":null}))
            .unwrap_err()
            .is(IDICON_003)
    )
}

#[test]
fn negative_size() {
    assert!(
        IdenticonOptions::try_from(&json!({"size":-7}))
            .unwrap_err()
            .is(IDICON_003)
    )
}

#[test]
fn negative_padding() {
    assert!(
        IdenticonOptions::try_from(&json!({"padding":-1}))
            .unwrap_err()
            .is(IDICON_004)
    )
}

#[test]
fn fractional_padding() {
    assert!(
        IdenticonOptions::try_from(&json!({"padding":0.2}))
            .unwrap_err()
            .is(IDICON_004)
    )
}

#[test]
fn no_interior() {
    assert!(
        IdenticonOptions::try_from(&json!({"size":7,"padding":1}))
            .unwrap_err()
            .is(IDICON_005)
    )
}

#[test]
fn too_much_padding_does_not_overflow() {
    assert!(
        icon()
            .to_data_url(
                Format::Png,
                &IdenticonOptions {
                    padding: u32::MAX,
                    ..Default::default()
                }
            )
            .unwrap_err()
            .is(IDICON_005)
    )
}

#[test]
fn negative_saturation() {
    assert!(
        icon()
            .to_svg(&IdenticonOptions {
                saturation: -0.1,
                ..Default::default()
            })
            .unwrap_err()
            .is(IDICON_006)
    )
}

#[test]
fn oversaturation() {
    assert!(
        icon()
            .to_data_url(
                Format::Svg,
                &IdenticonOptions {
                    saturation: 1.1,
                    ..Default::default()
                }
            )
            .unwrap_err()
            .is(IDICON_006)
    )
}

#[test]
fn non_finite_saturation() {
    assert!(
        icon()
            .to_png(&IdenticonOptions {
                saturation: f64::NAN,
                ..Default::default()
            })
            .unwrap_err()
            .is(IDICON_006)
    )
}

#[test]
fn string_saturation() {
    assert!(
        IdenticonOptions::try_from(&json!({"saturation":"0.7"}))
            .unwrap_err()
            .is(IDICON_006)
    )
}

#[test]
fn negative_value() {
    assert!(
        icon()
            .to_svg(&IdenticonOptions {
                value: -0.1,
                ..Default::default()
            })
            .unwrap_err()
            .is(IDICON_007)
    )
}

#[test]
fn high_value() {
    assert!(
        IdenticonOptions::try_from(&json!({"value":1.1}))
            .unwrap_err()
            .is(IDICON_007)
    )
}

#[test]
fn infinite_value() {
    assert!(
        icon()
            .to_png(&IdenticonOptions {
                value: f64::INFINITY,
                ..Default::default()
            })
            .unwrap_err()
            .is(IDICON_007)
    )
}

#[test]
fn string_value() {
    assert!(
        IdenticonOptions::try_from(&json!({"value":"0.8"}))
            .unwrap_err()
            .is(IDICON_007)
    )
}

#[test]
fn null_background() {
    assert!(
        IdenticonOptions::try_from(&json!({"background":null}))
            .unwrap_err()
            .is(IDICON_008)
    )
}

#[test]
fn named_background() {
    assert!(
        icon()
            .data_url_from_json(&json!({"format":"svg","background":"white"}))
            .unwrap_err()
            .is(IDICON_008)
    )
}

#[test]
fn short_color() {
    assert!(
        IdenticonOptions::try_from(&json!({"background":"#fff"}))
            .unwrap_err()
            .is(IDICON_008)
    )
}

#[test]
fn color_with_alpha() {
    assert!(
        IdenticonOptions::try_from(&json!({"background":"#12345678"}))
            .unwrap_err()
            .is(IDICON_008)
    )
}

#[test]
fn invalid_hex() {
    assert!(
        IdenticonOptions::try_from(&json!({"background":"#xyzxyz"}))
            .unwrap_err()
            .is(IDICON_008)
    )
}

#[test]
fn markup() {
    assert!(
        IdenticonOptions::try_from(&json!({"background":"<script/>"}))
            .unwrap_err()
            .is(IDICON_008)
    )
}

#[test]
fn options_not_an_object() {
    assert!(
        IdenticonOptions::try_from(&json!(true))
            .unwrap_err()
            .is(IDICON_002)
    )
}

#[test]
fn data_url_options_not_an_object() {
    assert!(
        icon()
            .data_url_from_json(&json!([]))
            .unwrap_err()
            .is(IDICON_002)
    )
}

#[test]
fn data_url_missing_format() {
    assert!(
        icon()
            .data_url_from_json(&json!({}))
            .unwrap_err()
            .is(IDICON_009)
    )
}

#[test]
fn data_url_unknown_format() {
    assert!(
        icon()
            .data_url_from_json(&json!({"format":"jpeg"}))
            .unwrap_err()
            .is(IDICON_009)
    )
}

#[test]
fn data_url_case_sensitive() {
    assert!(
        icon()
            .data_url_from_json(&json!({"format":"SVG"}))
            .unwrap_err()
            .is(IDICON_009)
    )
}

#[test]
fn retains_encoder_cause() {
    let e = encode_png(7, &[]).unwrap_err();
    assert!(e.is(IDICON_010));
    assert_eq!(e.data(), Some(&json!({"size":7})));
    assert!(
        std::error::Error::source(&e)
            .unwrap()
            .is::<png::EncodingError>()
    )
}

#[test]
fn guard_encoder_allocation() {
    assert!(encode_png(u32::MAX, &[]).unwrap_err().is(IDICON_010))
}

#[test]
fn address_first() {
    assert!(
        identicon_svg(
            "bad",
            &IdenticonOptions {
                size: 1,
                ..Default::default()
            }
        )
        .unwrap_err()
        .is(IDICON_001)
    )
}

#[test]
fn render_failure_and_metadata() {
    let e = identicon_svg(
        KEY,
        &IdenticonOptions {
            size: 0,
            ..Default::default()
        },
    )
    .unwrap_err();
    assert!(e.is(IDICON_003));
    assert_eq!(e.to_json()["code"], "IDICON_003");
    assert_eq!(e.source, "@colibri/identicon")
}
