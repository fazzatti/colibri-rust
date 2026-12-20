use stellar_colibri::asset::SacMethod;

#[test]
fn decimals_symbol() {
    assert_eq!(SacMethod::Decimals.name(), "decimals");
}

#[test]
fn name_symbol() {
    assert_eq!(SacMethod::Name.name(), "name");
}

#[test]
fn symbol_identifier() {
    assert_eq!(SacMethod::Symbol.name(), "symbol");
}

#[test]
fn allowance_symbol() {
    assert_eq!(SacMethod::Allowance.name(), "allowance");
}

#[test]
fn approve_symbol() {
    assert_eq!(SacMethod::Approve.name(), "approve");
}

#[test]
fn balance_symbol() {
    assert_eq!(SacMethod::Balance.name(), "balance");
}

#[test]
fn authorized_symbol() {
    assert_eq!(SacMethod::Authorized.name(), "authorized");
}

#[test]
fn trust_symbol() {
    assert_eq!(SacMethod::Trust.name(), "trust");
}

#[test]
fn transfer_symbol() {
    assert_eq!(SacMethod::Transfer.name(), "transfer");
}

#[test]
fn transfer_from_symbol() {
    assert_eq!(SacMethod::TransferFrom.name(), "transfer_from");
}

#[test]
fn burn_symbol() {
    assert_eq!(SacMethod::Burn.name(), "burn");
}

#[test]
fn burn_from_symbol() {
    assert_eq!(SacMethod::BurnFrom.name(), "burn_from");
}

#[test]
fn set_admin_symbol() {
    assert_eq!(SacMethod::SetAdmin.name(), "set_admin");
}

#[test]
fn admin_symbol() {
    assert_eq!(SacMethod::Admin.name(), "admin");
}

#[test]
fn set_authorized_symbol() {
    assert_eq!(SacMethod::SetAuthorized.name(), "set_authorized");
}

#[test]
fn mint_symbol() {
    assert_eq!(SacMethod::Mint.name(), "mint");
}

#[test]
fn clawback_symbol() {
    assert_eq!(SacMethod::Clawback.name(), "clawback");
}
