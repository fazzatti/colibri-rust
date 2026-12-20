use super::*;
use Segment::Any;
use sac::*;
use stellar_colibri::asset::{canonical, issued_asset};
fn usd() -> Asset {
    issued_asset("USD", account()).unwrap()
}
fn issued() -> ScVal {
    string(&canonical(&usd()))
}
fn xlm() -> ScVal {
    string("native")
}
fn invalid() -> ScVal {
    string("invalid-asset")
}
fn approve(asset: ScVal) -> Event {
    event(
        vec![symbol("approve"), address(), contract(), asset],
        approval(),
    )
}
fn burn(asset: ScVal) -> Event {
    event(vec![symbol("burn"), address(), asset], amount())
}
fn clawback(asset: ScVal) -> Event {
    event(vec![symbol("clawback"), address(), asset], amount())
}
fn mint(asset: ScVal) -> Event {
    event(vec![symbol("mint"), address(), asset], amount())
}
fn admin(asset: ScVal) -> Event {
    event(vec![symbol("set_admin"), address(), asset], contract())
}
fn auth(asset: ScVal) -> Event {
    event(
        vec![symbol("set_authorized"), address(), asset],
        ScVal::Bool(true),
    )
}
fn transfer(asset: ScVal) -> Event {
    event(
        vec![symbol("transfer"), address(), contract(), asset],
        amount(),
    )
}

#[test]
fn approve_schema() {
    let schema = ApproveEvent::schema();
    assert_eq!(schema.name, "approve");
    assert_eq!(schema.topics.len(), 3);
    assert_eq!(schema.value.primary, Some(ScValType::Vec));
    assert!(!schema.prefix)
}

#[test]
fn approve_valid() {
    assert!(ApproveEvent::is(&approve(issued())))
}

#[test]
fn approve_native() {
    assert!(ApproveEvent::is(&approve(xlm())))
}

#[test]
fn approve_needs_asset() {
    assert!(!ApproveEvent::is(&event(
        vec![symbol("approve"), address(), contract()],
        approval()
    )))
}

#[test]
fn approve_extra_topic() {
    let mut e = approve(xlm());
    e.scval_topics.push(symbol("extra"));
    assert!(!ApproveEvent::is(&e))
}

#[test]
fn approve_fields() {
    let v = ApproveEvent::from_event(&approve(issued())).unwrap();
    assert_eq!(v.asset().unwrap(), usd());
    assert_eq!(v.amount, 1_000_000);
    assert_eq!(v.live_until_ledger, 550);
    assert_eq!(v.from, ScAddress::Account(account()));
    assert_eq!(v.spender, ScAddress::Contract(id()))
}

#[test]
fn approve_bad_asset() {
    assert!(
        ApproveEvent::from_event(&approve(invalid()))
            .unwrap()
            .asset()
            .unwrap_err()
            .is(EVT_008)
    )
}

#[test]
fn approve_owner_account() {
    let v = ApproveEvent::from_event(&approve(xlm())).unwrap();
    assert!(v.from.is_account());
    assert!(!v.from.is_contract());
    assert!(v.spender.is_contract())
}

#[test]
fn approve_owner_contract() {
    let e = event(
        vec![symbol("approve"), contract(), address(), xlm()],
        approval(),
    );
    let v = ApproveEvent::from_event(&e).unwrap();
    assert!(v.from.is_contract());
    assert!(!v.from.is_account());
    assert!(v.spender.is_account())
}

#[test]
fn approve_filter() {
    assert_eq!(
        ApproveEvent::to_topic_filter(&[]).unwrap(),
        [symbol("approve").into(), Any, Any, Any]
    )
}

#[test]
fn approve_from_filter() {
    assert_eq!(
        ApproveEvent::to_topic_filter(&[("from", address())]).unwrap(),
        [symbol("approve").into(), address().into(), Any, Any]
    )
}

#[test]
fn approve_spender_filter() {
    assert_eq!(
        ApproveEvent::to_topic_filter(&[("spender", contract())]).unwrap(),
        [symbol("approve").into(), Any, contract().into(), Any]
    )
}

#[test]
fn burn_schema() {
    let s = BurnEvent::schema();
    assert_eq!(s.name, "burn");
    assert_eq!(s.topics.len(), 2);
    assert_eq!(s.value.primary, Some(ScValType::I128))
}

#[test]
fn burn_valid() {
    assert!(BurnEvent::is(&burn(issued())))
}

#[test]
fn burn_native() {
    assert!(BurnEvent::is(&burn(xlm())))
}

#[test]
fn burn_needs_asset() {
    assert!(!BurnEvent::is(&event(
        vec![symbol("burn"), address()],
        amount()
    )))
}

#[test]
fn burn_wrong_topics() {
    assert!(!BurnEvent::is(&event(vec![symbol("burn")], amount())))
}

#[test]
fn burn_fields() {
    let v = BurnEvent::from_event(&burn(issued())).unwrap();
    assert_eq!(v.from, ScAddress::Account(account()));
    assert_eq!(v.asset().unwrap(), usd());
    assert_eq!(v.amount, 1_000_000)
}

#[test]
fn burn_bad_asset() {
    assert!(
        BurnEvent::from_event(&burn(invalid()))
            .unwrap()
            .asset()
            .unwrap_err()
            .is(EVT_008)
    )
}

#[test]
fn burn_owner_account() {
    assert!(
        BurnEvent::from_event(&burn(xlm()))
            .unwrap()
            .from
            .is_account()
    )
}

#[test]
fn burn_owner_contract() {
    assert!(
        BurnEvent::from_event(&event(vec![symbol("burn"), contract(), xlm()], amount()))
            .unwrap()
            .from
            .is_contract()
    )
}

#[test]
fn burn_filter() {
    assert_eq!(
        BurnEvent::to_topic_filter(&[]).unwrap(),
        [symbol("burn").into(), Any, Any]
    )
}

#[test]
fn burn_from_filter() {
    assert_eq!(
        BurnEvent::to_topic_filter(&[("from", address())]).unwrap(),
        [symbol("burn").into(), address().into(), Any]
    )
}

#[test]
fn clawback_schema() {
    let s = ClawbackEvent::schema();
    assert_eq!(s.name, "clawback");
    assert_eq!(s.topics.len(), 2);
    assert_eq!(s.value.name, "amount")
}

#[test]
fn clawback_valid() {
    assert!(ClawbackEvent::is(&clawback(issued())))
}

#[test]
fn clawback_native() {
    assert!(ClawbackEvent::is(&clawback(xlm())))
}

#[test]
fn clawback_needs_asset() {
    assert!(!ClawbackEvent::is(&event(
        vec![symbol("clawback"), address()],
        amount()
    )))
}

#[test]
fn clawback_wrong_count() {
    assert!(!ClawbackEvent::is(&event(
        vec![symbol("clawback")],
        amount()
    )))
}

#[test]
fn clawback_fields() {
    let v = ClawbackEvent::from_event(&clawback(issued())).unwrap();
    assert_eq!(v.from, ScAddress::Account(account()));
    assert_eq!(v.asset().unwrap(), usd());
    assert_eq!(v.amount, 1_000_000)
}

#[test]
fn clawback_bad_asset() {
    assert!(
        ClawbackEvent::from_event(&clawback(invalid()))
            .unwrap()
            .asset()
            .unwrap_err()
            .is(EVT_008)
    )
}

#[test]
fn clawback_from_account() {
    assert!(
        ClawbackEvent::from_event(&clawback(xlm()))
            .unwrap()
            .from
            .is_account()
    )
}

#[test]
fn clawback_from_contract() {
    assert!(
        ClawbackEvent::from_event(&event(
            vec![symbol("clawback"), contract(), xlm()],
            amount()
        ))
        .unwrap()
        .from
        .is_contract()
    )
}

#[test]
fn clawback_filter() {
    assert_eq!(
        ClawbackEvent::to_topic_filter(&[]).unwrap(),
        [symbol("clawback").into(), Any, Any]
    )
}

#[test]
fn clawback_from_filter() {
    assert_eq!(
        ClawbackEvent::to_topic_filter(&[("from", address())]).unwrap(),
        [symbol("clawback").into(), address().into(), Any]
    )
}

#[test]
fn mint_schema() {
    let s = MintEvent::schema();
    assert_eq!(s.name, "mint");
    assert_eq!(s.topics.len(), 2);
    assert_eq!(s.value.primary, Some(ScValType::I128))
}

#[test]
fn mint_valid() {
    assert!(MintEvent::is(&mint(issued())))
}

#[test]
fn mint_native() {
    assert!(MintEvent::is(&mint(xlm())))
}

#[test]
fn mint_needs_asset() {
    assert!(!MintEvent::is(&event(
        vec![symbol("mint"), address()],
        amount()
    )))
}

#[test]
fn mint_wrong_count() {
    assert!(!MintEvent::is(&event(vec![symbol("mint")], amount())))
}

#[test]
fn mint_wrong_name() {
    assert!(!MintEvent::is(&burn(xlm())))
}

#[test]
fn mint_muxed() {
    assert!(MintEvent::is(&Event {
        scval_value: mixed(),
        ..mint(xlm())
    }))
}

#[test]
fn mint_wrong_destination() {
    assert!(!MintEvent::is(&event(
        vec![symbol("mint"), ScVal::U32(3), issued()],
        amount()
    )))
}

#[test]
fn mint_wrong_asset_type() {
    assert!(!MintEvent::is(&mint(ScVal::U32(3))))
}

#[test]
fn mint_wrong_amount() {
    assert!(!MintEvent::is(&Event {
        scval_value: string("invalid"),
        ..mint(xlm())
    }))
}

#[test]
fn mint_fields() {
    let v = MintEvent::from_event(&mint(issued())).unwrap();
    assert_eq!(v.to, ScAddress::Account(account()));
    assert_eq!(v.asset().unwrap(), usd());
    assert_eq!(v.amount, 1_000_000)
}

#[test]
fn mint_bad_asset() {
    assert!(
        MintEvent::from_event(&mint(invalid()))
            .unwrap()
            .asset()
            .unwrap_err()
            .is(EVT_008)
    )
}

#[test]
fn mint_mismatch() {
    assert!(MintEvent::from_event(&burn(xlm())).unwrap_err().is(EVT_005))
}

#[test]
fn mint_to_account() {
    assert!(MintEvent::from_event(&mint(xlm())).unwrap().to.is_account())
}

#[test]
fn mint_to_contract() {
    assert!(
        MintEvent::from_event(&event(vec![symbol("mint"), contract(), xlm()], amount()))
            .unwrap()
            .to
            .is_contract()
    )
}

#[test]
fn mint_muxed_fields() {
    let v = MintEvent::from_event(&Event {
        scval_value: mixed(),
        ..mint(xlm())
    })
    .unwrap();
    assert_eq!(v.to_muxed_id, Some(EventMuxedId::Id(42)));
    assert_eq!(v.amount, 1_000_000)
}

#[test]
fn mint_simple() {
    assert!(
        MintEvent::from_event(&mint(xlm()))
            .unwrap()
            .to_muxed_id
            .is_none()
    )
}

#[test]
fn mint_bad_map() {
    assert!(
        MintEvent::from_event(&Event {
            scval_value: values::record([("amount", ScVal::Bool(false))]).unwrap(),
            ..mint(xlm())
        })
        .unwrap_err()
        .is(EVT_007)
    )
}

#[test]
fn mint_filter() {
    assert_eq!(
        MintEvent::to_topic_filter(&[]).unwrap(),
        [symbol("mint").into(), Any, Any]
    )
}

#[test]
fn mint_to_filter() {
    assert_eq!(
        MintEvent::to_topic_filter(&[("to", address())]).unwrap(),
        [symbol("mint").into(), address().into(), Any]
    )
}

#[test]
fn mint_recognizes_muxed() {
    assert!(is_event_muxed_data(&mixed()))
}

#[test]
fn mint_recognizes_map_without_id() {
    assert!(is_event_muxed_data(&amount_map()))
}

#[test]
fn mint_simple_amount_is_not_mapping() {
    assert!(!is_event_muxed_data(&amount()))
}

#[test]
fn mint_array_is_not_mapping() {
    assert!(!is_event_muxed_data(&approval()))
}

#[test]
fn admin_schema() {
    let s = SetAdminEvent::schema();
    assert_eq!(s.name, "set_admin");
    assert_eq!(s.topics[0].name, "admin");
    assert_eq!(s.value.name, "newAdmin")
}

#[test]
fn admin_valid() {
    assert!(SetAdminEvent::is(&admin(issued())))
}

#[test]
fn admin_native() {
    assert!(SetAdminEvent::is(&admin(xlm())))
}

#[test]
fn admin_wrong_count() {
    assert!(!SetAdminEvent::is(&event(
        vec![symbol("set_admin"), address()],
        contract()
    )))
}

#[test]
fn admin_wrong_name() {
    assert!(!SetAdminEvent::is(&event(
        vec![symbol("admin"), address(), issued()],
        contract()
    )))
}

#[test]
fn admin_fields() {
    let v = SetAdminEvent::from_event(&admin(issued())).unwrap();
    assert_eq!(v.admin, ScAddress::Account(account()));
    assert_eq!(v.new_admin, ScAddress::Contract(id()));
    assert_eq!(v.asset().unwrap(), usd())
}

#[test]
fn admin_bad_asset() {
    assert!(
        SetAdminEvent::from_event(&admin(invalid()))
            .unwrap()
            .asset()
            .unwrap_err()
            .is(EVT_008)
    )
}

#[test]
fn admin_account() {
    let v = SetAdminEvent::from_event(&admin(xlm())).unwrap();
    assert!(v.admin.is_account());
    assert!(v.new_admin.is_contract())
}

#[test]
fn admin_contract() {
    let v = SetAdminEvent::from_event(&event(
        vec![symbol("set_admin"), contract(), xlm()],
        address(),
    ))
    .unwrap();
    assert!(v.admin.is_contract());
    assert!(v.new_admin.is_account())
}

#[test]
fn admin_filter() {
    assert_eq!(
        SetAdminEvent::to_topic_filter(&[]).unwrap(),
        [symbol("set_admin").into(), Any, Any]
    )
}

#[test]
fn admin_named_filter() {
    assert_eq!(
        SetAdminEvent::to_topic_filter(&[("admin", contract())]).unwrap(),
        [symbol("set_admin").into(), contract().into(), Any]
    )
}

#[test]
fn auth_schema() {
    let s = SetAuthorizedEvent::schema();
    assert_eq!(s.name, "set_authorized");
    assert_eq!(s.topics[0].name, "account");
    assert_eq!(s.value.name, "authorize")
}

#[test]
fn auth_valid() {
    assert!(SetAuthorizedEvent::is(&auth(issued())))
}

#[test]
fn auth_native() {
    assert!(SetAuthorizedEvent::is(&auth(xlm())))
}

#[test]
fn auth_wrong_count() {
    assert!(!SetAuthorizedEvent::is(&event(
        vec![symbol("set_authorized")],
        ScVal::Bool(false)
    )))
}

#[test]
fn auth_wrong_name() {
    assert!(!SetAuthorizedEvent::is(&event(
        vec![symbol("auth"), address(), xlm()],
        ScVal::Bool(false)
    )))
}

#[test]
fn authorize() {
    let v = SetAuthorizedEvent::from_event(&auth(issued())).unwrap();
    assert_eq!(v.account, ScAddress::Account(account()));
    assert_eq!(v.asset().unwrap(), usd());
    assert!(v.authorize)
}

#[test]
fn revoke() {
    let v = SetAuthorizedEvent::from_event(&Event {
        scval_value: ScVal::Bool(false),
        ..auth(xlm())
    })
    .unwrap();
    assert!(!v.authorize)
}

#[test]
fn auth_bad_asset() {
    assert!(
        SetAuthorizedEvent::from_event(&auth(invalid()))
            .unwrap()
            .asset()
            .unwrap_err()
            .is(EVT_008)
    )
}

#[test]
fn auth_account() {
    assert!(
        SetAuthorizedEvent::from_event(&auth(xlm()))
            .unwrap()
            .account
            .is_account()
    )
}

#[test]
fn auth_contract() {
    assert!(
        SetAuthorizedEvent::from_event(&event(
            vec![symbol("set_authorized"), contract(), xlm()],
            ScVal::Bool(true)
        ))
        .unwrap()
        .account
        .is_contract()
    )
}

#[test]
fn auth_filter() {
    assert_eq!(
        SetAuthorizedEvent::to_topic_filter(&[]).unwrap(),
        [symbol("set_authorized").into(), Any, Any]
    )
}

#[test]
fn auth_named_filter() {
    assert_eq!(
        SetAuthorizedEvent::to_topic_filter(&[("account", address())]).unwrap(),
        [symbol("set_authorized").into(), address().into(), Any]
    )
}

#[test]
fn transfer_schema() {
    let s = TransferEvent::schema();
    assert_eq!(s.name, "transfer");
    assert_eq!(s.topics.len(), 3);
    assert_eq!(s.topics[2].name, "asset");
    assert_eq!(s.value.name, "amount")
}

#[test]
fn transfer_valid() {
    assert!(TransferEvent::is(&transfer(issued())))
}

#[test]
fn transfer_native() {
    assert!(TransferEvent::is(&transfer(xlm())))
}

#[test]
fn transfer_needs_asset() {
    assert!(!TransferEvent::is(&event(
        vec![symbol("transfer"), address(), contract()],
        amount()
    )))
}

#[test]
fn transfer_wrong_name() {
    let mut e = transfer(xlm());
    e.scval_topics[0] = symbol("mint");
    assert!(!TransferEvent::is(&e))
}

#[test]
fn transfer_muxed() {
    assert!(TransferEvent::is(&Event {
        scval_value: mixed(),
        ..transfer(xlm())
    }))
}

#[test]
fn transfer_wrong_owner() {
    assert!(!TransferEvent::is(&event(
        vec![symbol("transfer"), ScVal::Bool(true), contract(), issued()],
        amount()
    )))
}

#[test]
fn transfer_wrong_destination() {
    assert!(!TransferEvent::is(&event(
        vec![symbol("transfer"), address(), ScVal::Bool(true), issued()],
        amount()
    )))
}

#[test]
fn transfer_wrong_asset_type() {
    assert!(!TransferEvent::is(&transfer(ScVal::Bool(true))))
}

#[test]
fn transfer_invalid_value() {
    assert!(!TransferEvent::is(&Event {
        scval_value: ScVal::Bool(false),
        ..transfer(xlm())
    }))
}

#[test]
fn transfer_fields() {
    let v = TransferEvent::from_event(&transfer(issued())).unwrap();
    assert_eq!(v.from, ScAddress::Account(account()));
    assert_eq!(v.to, ScAddress::Contract(id()));
    assert_eq!(v.amount, 1_000_000);
    assert_eq!(v.asset().unwrap(), usd())
}

#[test]
fn transfer_bad_asset() {
    assert!(
        TransferEvent::from_event(&transfer(invalid()))
            .unwrap()
            .asset()
            .unwrap_err()
            .is(EVT_008)
    )
}

#[test]
fn transfer_mismatch() {
    assert!(
        TransferEvent::from_event(&mint(xlm()))
            .unwrap_err()
            .is(EVT_005)
    )
}

#[test]
fn transfer_from_account() {
    let v = TransferEvent::from_event(&transfer(xlm())).unwrap();
    assert!(v.from.is_account());
    assert!(v.to.is_contract())
}

#[test]
fn transfer_from_contract() {
    let v = TransferEvent::from_event(&event(
        vec![symbol("transfer"), contract(), address(), issued()],
        amount(),
    ))
    .unwrap();
    assert!(v.from.is_contract());
    assert!(v.to.is_account())
}

#[test]
fn transfer_simple() {
    assert!(
        TransferEvent::from_event(&transfer(xlm()))
            .unwrap()
            .to_muxed_id
            .is_none()
    )
}

#[test]
fn transfer_muxed_fields() {
    let v = TransferEvent::from_event(&Event {
        scval_value: mixed(),
        ..transfer(xlm())
    })
    .unwrap();
    assert_eq!(v.amount, 1_000_000);
    assert_eq!(v.to_muxed_id, Some(EventMuxedId::Id(42)))
}

#[test]
fn transfer_invalid_map() {
    let e = Event {
        scval_value: values::record([("other", amount())]).unwrap(),
        ..transfer(xlm())
    };
    assert!(TransferEvent::from_event(&e).unwrap_err().is(EVT_007))
}

#[test]
fn transfer_filter() {
    assert_eq!(
        TransferEvent::to_topic_filter(&[]).unwrap(),
        [symbol("transfer").into(), Any, Any, Any]
    )
}

#[test]
fn transfer_from_filter() {
    assert_eq!(
        TransferEvent::to_topic_filter(&[("from", address())]).unwrap(),
        [symbol("transfer").into(), address().into(), Any, Any]
    )
}

#[test]
fn transfer_to_filter() {
    assert_eq!(
        TransferEvent::to_topic_filter(&[("to", contract())]).unwrap(),
        [symbol("transfer").into(), Any, contract().into(), Any]
    )
}

#[test]
fn transfer_recognizes_record() {
    assert!(is_event_muxed_data(
        &values::record([("amount", amount()), ("to_muxed_id", string("send"))]).unwrap()
    ))
}

#[test]
fn transfer_recognizes_amount_map() {
    assert!(is_event_muxed_data(
        &values::map([(string("amount"), amount())]).unwrap()
    ))
}

#[test]
fn transfer_simple_amount_is_not_mapping() {
    assert!(!is_event_muxed_data(&ScVal::from(15i128)))
}

#[test]
fn transfer_array_is_not_mapping() {
    assert!(!is_event_muxed_data(
        &values::vector(vec![amount()]).unwrap()
    ))
}
