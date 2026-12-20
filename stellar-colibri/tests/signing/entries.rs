use super::*;
use auth::*;
use values::SorobanValue;
fn params() -> AuthEntryParams {
    auth_entry_to_params(&entry()).unwrap()
}

#[test]
fn contract_invocation_with_typed_arguments() {
    let child =
        InvocationParams::new(contract(), "notify", vec![3i128.to_scval().unwrap()]).unwrap();
    let parent = InvocationParams::new(contract(), "run", vec![true.to_scval().unwrap()])
        .unwrap()
        .with_child(child);
    let node = SorobanAuthorizedInvocation::try_from(parent.clone()).unwrap();
    assert_eq!(node.sub_invocations.len(), 1);
    assert_eq!(InvocationParams::try_from(&node).unwrap(), parent);
}

#[test]
fn invalid_function_name() {
    assert!(InvocationParams::new(contract(), &"n".repeat(33), vec![]).is_err());
}

#[test]
fn prebuilt_values() {
    let invocation = InvocationParams::new(contract(), "emit", vec![ScVal::U64(18)]).unwrap();
    let node: SorobanAuthorizedInvocation = invocation.try_into().unwrap();
    let SorobanAuthorizedFunction::ContractFn(f) = node.function else {
        panic!()
    };
    assert_eq!(f.args.as_slice(), &[ScVal::U64(18)]);
}

#[test]
fn no_param_shape_for_source() {
    assert!(
        auth_entry_to_params(&SorobanAuthorizationEntry::default())
            .unwrap_err()
            .is(HLP_XDR_18)
    );
}

#[test]
fn cannot_flatten_v2_or_delegates() {
    assert!(auth_entry_to_params(&v2()).unwrap_err().is(HLP_XDR_19));
    assert!(
        auth_entry_to_params(&tree().prepare(&entry(), 93).unwrap())
            .unwrap_err()
            .is(HLP_XDR_19)
    );
}

#[test]
fn cannot_flatten_contract_creation() {
    let mut e = entry();
    e.root_invocation.function =
        SorobanAuthorizedFunction::CreateContractHostFn(Default::default());
    assert!(auth_entry_to_params(&e).unwrap_err().is(HLP_XDR_17));
}

#[test]
fn roundtrip_credentials_and_nonce() {
    let mut p = params();
    p.credentials.nonce = i64::MIN;
    p.credentials.signature = ScVal::Void;
    let e = params_to_auth_entry(p.clone()).unwrap();
    assert_eq!(auth_entry_to_params(&e).unwrap(), p);
}

#[test]
fn entry_order_is_preserved() {
    let mut extra = params();
    extra.credentials.nonce = 90;
    let entries = params_to_auth_entries(vec![params(), extra]).unwrap();
    assert_eq!(entries[0], entry());
    assert_eq!(address_credentials(&entries[1]).unwrap().nonce, 90);
}

#[test]
fn retains_address_and_large_signed_amount() {
    let mut p = params();
    p.root_invocation = InvocationParams::new(
        contract(),
        "transfer",
        vec![
            contract().to_scval().unwrap(),
            i128::MIN.to_scval().unwrap(),
        ],
    )
    .unwrap();
    assert_eq!(
        auth_entry_to_params(&params_to_auth_entry(p.clone()).unwrap()).unwrap(),
        p
    );
}

#[test]
fn scalar_roundtrip_preserves_widths() {
    let args = vec![
        ScVal::Void,
        ScVal::Bool(false),
        ScVal::U32(7),
        ScVal::I32(-7),
        ScVal::U64(7),
        ScVal::I64(-7),
        ScVal::from(7u128),
        ScVal::from(-7i128),
        values::I256::MIN.to_scval().unwrap(),
        values::U256::MAX.to_scval().unwrap(),
        ScVal::Timepoint(TimePoint(7)),
        ScVal::Duration(Duration(7)),
        ScVal::Address(contract()),
        values::bytes([7]).unwrap(),
        values::string("seven").unwrap(),
        values::symbol("seven").unwrap(),
    ];
    let mut input = params();
    input.root_invocation = InvocationParams::new(contract(), "all", args).unwrap();
    let xdr = wire::encode(&params_to_auth_entry(input.clone()).unwrap()).unwrap();
    assert_eq!(
        auth_entry_to_params(&wire::decode(xdr).unwrap()).unwrap(),
        input
    );
}

#[test]
fn retains_complex_parameters() {
    let complex =
        values::record([("data", values::vector(vec![ScVal::U32(12)]).unwrap())]).unwrap();
    let mut p = params();
    p.root_invocation = InvocationParams::new(contract(), "accept", vec![complex]).unwrap();
    assert_eq!(
        auth_entry_to_params(&params_to_auth_entry(p.clone()).unwrap()).unwrap(),
        p
    );
}

#[test]
fn legacy_and_v2_credentials() {
    let legacy = entry();
    let new = v2();
    assert_eq!(address_credentials(&legacy), address_credentials(&new));
    assert_eq!(
        address_credentials(&new).unwrap().address,
        local().address()
    );
}

#[test]
fn delegated_credentials_are_top_level() {
    let prepared = tree().prepare(&v2(), 727).unwrap();
    let top = address_credentials(&prepared).unwrap();
    assert_eq!(top.signature_expiration_ledger, 727);
    assert_eq!(top.address, local().address());
    assert_eq!(top.signature, ScVal::Void);
}

#[test]
fn source_has_no_address() {
    assert!(address_credentials(&SorobanAuthorizationEntry::default()).is_none());
}

#[test]
fn accepts_legacy_struct_from_wire() {
    let legacy = wire::from_base64(oracle("legacy")).unwrap();
    assert_eq!(address_credentials(&legacy).unwrap().nonce, 7);
}

#[test]
fn no_source_signatures() {
    assert!(auth::signatures(&SorobanAuthorizationEntry::default()).is_empty());
}

#[test]
fn one_address_signature() {
    let e = entry();
    assert_eq!(
        auth::signatures(&e),
        vec![&address_credentials(&e).unwrap().signature]
    );
}

#[test]
fn delegated_depth_first_order() {
    let e = wire::from_base64(oracle("tree")).unwrap();
    let sigs = auth::signatures(&e);
    assert_eq!(sigs.len(), 3);
    assert_eq!(
        parse_signatures(sigs[0]).unwrap()[0].public_key,
        local().public_key()
    );
    assert_eq!(
        parse_signatures(sigs[1]).unwrap()[0].public_key,
        LocalSigner::from_seed([2; 32]).public_key()
    );
    assert_eq!(
        parse_signatures(sigs[2]).unwrap()[0].public_key,
        LocalSigner::from_seed([3; 32]).public_key()
    );
}

#[test]
fn recognizes_delegation_in_later_entry() {
    assert!(operation_has_delegated_authorization(&hosted(vec![
        entry(),
        tree().prepare(&entry(), 22).unwrap()
    ])));
}

#[test]
fn excludes_non_delegated_operations() {
    assert!(!operation_has_delegated_authorization(&hosted(vec![v2()])));
    assert!(!operation_has_delegated_authorization(&Operation::default()));
}

#[test]
fn account_signer_address() {
    assert_eq!(address_signer(&entry()).unwrap(), &local().address());
}

#[test]
fn malformed_wire_fails_before_extraction() {
    assert!(
        wire::decode::<SorobanAuthorizationEntry>([255; 8])
            .unwrap_err()
            .is(HLP_XDR_09)
    );
}

#[test]
fn source_is_missing_signer() {
    assert!(
        address_signer(&Default::default())
            .unwrap_err()
            .is(HLP_XDR_14)
    );
}

#[test]
fn unsupported_address_signer() {
    let mut p = params();
    p.credentials.address = ScAddress::LiquidityPool(PoolId(Hash([0; 32])));
    assert!(
        address_signer(&params_to_auth_entry(p).unwrap())
            .unwrap_err()
            .is(HLP_XDR_03)
    );
}

#[test]
fn contract_signer_address() {
    let mut p = params();
    p.credentials.address = contract();
    assert_eq!(
        address_signer(&params_to_auth_entry(p).unwrap()).unwrap(),
        &contract()
    );
}

#[test]
fn address_discriminant() {
    assert_eq!(address_type(&entry()).unwrap(), ScAddressType::Account);
}

#[test]
fn malformed_base64_fails_before_address_type() {
    assert!(
        wire::from_base64::<SorobanAuthorizationEntry>("???")
            .unwrap_err()
            .is(HLP_XDR_09)
    );
}

#[test]
fn missing_address_type() {
    assert!(
        address_type(&Default::default())
            .unwrap_err()
            .is(HLP_XDR_16)
    );
}

#[test]
fn source_does_not_request_signatures() {
    let source = SorobanAuthorizationEntry::default();
    assert_eq!(
        authorize_entry(&source, 3, TESTNET, None, |_| panic!()).unwrap(),
        source
    );
    assert_eq!(
        with_signature(&source, 3, None, ScVal::Bool(true)).unwrap(),
        source
    );
    assert!(
        authorization_hash(&source, 3, TESTNET)
            .unwrap_err()
            .is(HLP_XDR_14)
    );
    assert!(!inspect(&source).signed);
    assert!(check_readiness(&source, u32::MAX).ready);
}

#[test]
fn v2_is_address_bound() {
    let mut p = params();
    p.credentials.address = contract();
    let other = params_to_auth_entry(p).unwrap();
    assert_eq!(
        authorization_hash(&entry(), 1, TESTNET).unwrap(),
        authorization_hash(&other, 1, TESTNET).unwrap()
    );
    let mut bound = v2();
    bound.credentials = SorobanCredentials::AddressV2(address_credentials(&other).unwrap().clone());
    assert_ne!(
        authorization_hash(&v2(), 1, TESTNET).unwrap(),
        authorization_hash(&bound, 1, TESTNET).unwrap()
    );
}

#[test]
fn missing_target_leaves_input_untouched() {
    let before = entry();
    assert!(
        local()
            .authorize_entry(&before, 22, TESTNET, Some(&contract()))
            .unwrap_err()
            .is(HLP_XDR_03)
    );
    assert_eq!(before, entry());
}

#[test]
fn readiness_expires_at_exclusive_boundary() {
    let e = wire::from_base64(oracle("tree")).unwrap();
    let info = inspect(&e);
    assert!(info.signed);
    assert_eq!(info.signers.len(), 3);
    assert_eq!(info.signature_expiration_ledger, Some(123));
    assert_eq!(info.address, Some(&local().address()));
    assert_eq!(info.nonce, Some(7));
    assert_eq!(
        info.credential_type,
        SorobanCredentialsType::AddressWithDelegates
    );
    assert!(check_readiness(&e, 122).ready);
    let due = check_readiness(&e, 123);
    assert!(due.expired);
    assert!(!due.ready);
    assert!(due.unsigned_by.is_empty());
}

#[test]
fn empty_vectors_are_unsigned() {
    let e = with_signature(&entry(), 87, None, ScVal::Vec(None)).unwrap();
    let info = inspect(&e);
    assert!(!info.signed);
    assert_eq!(info.signers[0].signatures, Some(vec![]));
    assert!(!signature_present(&values::vector(vec![]).unwrap()));
    let ready = check_readiness(&e, 1);
    assert!(!ready.expired);
    assert!(!ready.ready);
    assert_eq!(ready.unsigned_by, vec![local().address()]);
}

#[test]
fn custom_signature_preserved() {
    let e = authorize_entry(&entry(), 131, TESTNET, None, |_| Ok(ScVal::U32(9))).unwrap();
    let info = inspect(&e);
    assert!(info.signed);
    assert_eq!(info.signers[0].raw_signature, &ScVal::U32(9));
    assert!(info.signers[0].signatures.is_none());
}

#[test]
fn custom_signature_in_vector() {
    let v = values::vector(vec![ScVal::Bool(true)]).unwrap();
    assert!(parse_signatures(&v).is_none());
}

#[test]
fn unexpected_field_count() {
    let v = values::vector(vec![values::record([("x", ScVal::Void)]).unwrap()]).unwrap();
    assert!(parse_signatures(&v).is_none());
}

#[test]
fn unknown_key_field() {
    let v = values::vector(vec![
        values::record([("key", ScVal::Void), ("signature", ScVal::Void)]).unwrap(),
    ])
    .unwrap();
    assert!(parse_signatures(&v).is_none());
}

#[test]
fn key_wrong_length() {
    let v = values::vector(vec![
        values::record([
            ("public_key", values::bytes([1; 31]).unwrap()),
            ("signature", values::bytes([2; 64]).unwrap()),
        ])
        .unwrap(),
    ])
    .unwrap();
    assert!(parse_signatures(&v).is_none());
}

#[test]
fn signature_wrong_field_type() {
    let v = values::vector(vec![
        values::record([
            ("public_key", values::bytes([1; 32]).unwrap()),
            ("signature", ScVal::Void),
        ])
        .unwrap(),
    ])
    .unwrap();
    assert!(parse_signatures(&v).is_none());
}

#[test]
fn signature_wrong_length() {
    let v = values::vector(vec![
        values::record([
            ("public_key", values::bytes([1; 32]).unwrap()),
            ("signature", values::bytes([1; 63]).unwrap()),
        ])
        .unwrap(),
    ])
    .unwrap();
    assert!(parse_signatures(&v).is_none());
}

#[test]
fn propagated_callback_failure() {
    assert!(
        authorize_entry(&entry(), 2, TESTNET, None, |_| Err(GEN_000.failure()))
            .unwrap_err()
            .is(GEN_000)
    );
}
