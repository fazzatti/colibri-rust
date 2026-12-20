use stellar_colibri::{
    ScVal, SorobanValue, Spec,
    error::codes::*,
    wire::{self, XdrInput},
    xdr::ScSpecTypeDef,
};

#[test]
fn untyped_hex_encoding_includes_the_scval_tag() {
    assert_eq!(wire::to_hex(&ScVal::U32(42)).unwrap(), "000000030000002a");
}

#[test]
fn untyped_hexadecimal_input_accepts_capitals() {
    assert_eq!(
        wire::from_hex::<ScVal>("000000030000002A").unwrap(),
        ScVal::U32(42)
    );
}

#[test]
fn the_wire_reader_honors_a_smaller_caller_budget_before_decoding() {
    let e = wire::from_hex_with_limit::<ScVal>("000000030000002a", 7).unwrap_err();
    assert!(e.is(HLP_XDR_09));
    assert_eq!(
        e.details.as_deref(),
        Some("Hexadecimal XDR exceeds the configured byte limit")
    );
}

#[test]
fn byte_limit_includes_the_last_byte() {
    assert_eq!(
        wire::from_hex_with_limit::<ScVal>("000000030000002a", 8).unwrap(),
        ScVal::U32(42)
    );
}

#[test]
fn untyped_hex_reader_keeps_the_conversion_error() {
    assert!(
        wire::from_hex::<ScVal>("invalid")
            .unwrap_err()
            .is(HLP_XDR_09)
    );
}

#[test]
fn native_hexadecimal_encoding_has_fixed_width() {
    assert_eq!(42_u32.to_hex().unwrap(), "000000030000002a");
}

#[test]
fn typed_hex_reader_keeps_the_integer_width() {
    assert_eq!(u32::from_hex("000000030000002a").unwrap(), 42);
}

#[test]
fn non_hex_digits_have_a_value_error() {
    assert!(u32::from_hex("invalid").unwrap_err().is(SV_001));
}

#[test]
fn truncated_hexadecimal_xdr_is_rejected() {
    assert!(u32::from_hex("00000003").unwrap_err().is(SV_001));
}

#[test]
fn scope_of_hex_encoding_excludes_bytes_after_the_value() {
    assert!(u32::from_hex("000000030000002a00").is_err());
}

#[test]
fn u32_hex_cannot_decode_as_i32() {
    assert!(i32::from_hex("000000030000002a").unwrap_err().is(SV_002));
}

#[test]
fn binds_a_checked_scval_without_changing_its_representation() {
    let codec = Spec::default().codec(&ScSpecTypeDef::U32).unwrap();
    let value = codec.from_scval(ScVal::U32(42)).unwrap();
    assert_eq!(codec.accept(&value).unwrap(), &ScVal::U32(42));
    assert_eq!(value.to_xdr().unwrap(), [0, 0, 0, 3, 0, 0, 0, 42]);
}

#[test]
fn bound_value_from_hex_exposes_canonical_lowercase() {
    let codec = Spec::default().codec(&ScSpecTypeDef::U32).unwrap();
    let value = codec.from_xdr(XdrInput::Hex("000000030000002A")).unwrap();
    assert_eq!(value.identity(), codec.identity());
    assert_eq!(value.to_hex().unwrap(), "000000030000002a");
}

#[test]
fn dynamic_base64_reader_validates_the_contract_type() {
    let codec = Spec::default().codec(&ScSpecTypeDef::U32).unwrap();
    let value = codec.from_xdr(XdrInput::Base64("AAAAAwAAACo=")).unwrap();
    assert_eq!(value.to_base64().unwrap(), "AAAAAwAAACo=");
}

#[test]
fn dynamic_reader_rejects_wrong_discriminant_after_xdr_decode() {
    let codec = Spec::default().codec(&ScSpecTypeDef::I32).unwrap();
    let bytes = 42_u32.to_xdr().unwrap();
    let e = codec.from_xdr(XdrInput::Bytes(&bytes)).unwrap_err();
    assert!(e.is(SV_002));
}

#[test]
fn invalid_bytes_do_not_enter_the_declared_codec() {
    let codec = Spec::default().codec(&ScSpecTypeDef::U32).unwrap();
    assert!(
        codec
            .from_xdr(XdrInput::Hex("invalid"))
            .unwrap_err()
            .is(HLP_XDR_09)
    );
}
