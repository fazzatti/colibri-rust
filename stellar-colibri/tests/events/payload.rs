use super::*;
// A custom event schema can reuse the public typed payload decoders without a template.
fn fields() -> EventExtensions {
    EventExtensions::new()
}

#[test]
fn no_asset_topic() {
    assert!(
        sac_asset_name(&event(vec![], amount()))
            .unwrap_err()
            .is(EVT_008)
    )
}

#[test]
fn amount_is_required() {
    let v = values::record([("fee", amount())]).unwrap();
    assert!(!is_event_muxed_data(&v))
}

#[test]
fn small_amount_is_not_muxed() {
    let v = values::record([("amount", ScVal::U32(5))]).unwrap();
    assert!(!is_event_muxed_data(&v))
}

#[test]
fn text_address() {
    let e = event(
        vec![
            symbol("mint"),
            string(&account().to_string()),
            string("native"),
        ],
        amount(),
    );
    assert!(sac::MintEvent::from_event(&e).unwrap().to.is_account())
}

#[test]
fn transfer_too_short() {
    assert!(
        Transfer::decode(
            &event(vec![symbol("move"), address()], amount()),
            &mut fields()
        )
        .is_none()
    )
}

#[test]
fn transfer_invalid_from() {
    assert!(
        Transfer::decode(
            &event(vec![symbol("move"), ScVal::Void, address()], amount()),
            &mut fields()
        )
        .is_none()
    )
}

#[test]
fn transfer_invalid_to() {
    assert!(
        Transfer::decode(
            &event(vec![symbol("move"), contract(), string("bad")], amount()),
            &mut fields()
        )
        .is_none()
    )
}

#[test]
fn mint_too_short() {
    assert!(Mint::decode(&event(vec![], amount()), &mut fields()).is_none())
}

#[test]
fn mint_invalid_to() {
    assert!(
        Mint::decode(
            &event(vec![symbol("issue"), ScVal::Bool(true)], amount()),
            &mut fields()
        )
        .is_none()
    )
}

#[test]
fn burn_too_short() {
    assert!(Burn::decode(&event(vec![], amount()), &mut fields()).is_none())
}

#[test]
fn burn_invalid_from() {
    assert!(
        Burn::decode(
            &event(vec![symbol("redeem"), ScVal::Void], amount()),
            &mut fields()
        )
        .is_none()
    )
}

#[test]
fn burn_wrong_amount() {
    assert!(
        Burn::decode(
            &event(vec![symbol("redeem"), address()], ScVal::Bool(true)),
            &mut fields()
        )
        .is_none()
    )
}

#[test]
fn approval_too_short() {
    assert!(Approve::decode(&event(vec![symbol("allow")], approval()), &mut fields()).is_none())
}

#[test]
fn approval_invalid_from() {
    assert!(
        Approve::decode(
            &event(vec![symbol("allow"), ScVal::Void, contract()], approval()),
            &mut fields()
        )
        .is_none()
    )
}

#[test]
fn approval_invalid_spender() {
    assert!(
        Approve::decode(
            &event(vec![symbol("allow"), address(), ScVal::Void], approval()),
            &mut fields()
        )
        .is_none()
    )
}

#[test]
fn admin_too_short() {
    assert!(SetAdmin::decode(&event(vec![], contract()), &mut fields()).is_none())
}

#[test]
fn admin_invalid_old() {
    assert!(
        SetAdmin::decode(
            &event(vec![symbol("replace"), ScVal::Bool(true)], address()),
            &mut fields()
        )
        .is_none()
    )
}

#[test]
fn admin_invalid_new() {
    assert!(
        SetAdmin::decode(
            &event(vec![symbol("replace"), address()], ScVal::Void),
            &mut fields()
        )
        .is_none()
    )
}

#[test]
fn authorized_too_short() {
    assert!(SetAuthorized::decode(&event(vec![], ScVal::Bool(false)), &mut fields()).is_none())
}

#[test]
fn authorized_invalid_account() {
    assert!(
        SetAuthorized::decode(
            &event(vec![symbol("authorize"), string("bad")], ScVal::Bool(true)),
            &mut fields()
        )
        .is_none()
    )
}

#[test]
fn authorized_invalid_bool() {
    assert!(
        SetAuthorized::decode(
            &event(vec![symbol("authorize"), address()], ScVal::U32(1)),
            &mut fields()
        )
        .is_none()
    )
}
