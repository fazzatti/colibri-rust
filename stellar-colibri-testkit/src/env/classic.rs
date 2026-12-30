use super::*;
use OperationBody as Op;
use OperationResultTr as R;
use tx::{Execution, OpResult, bad, extension, liabilities, spendable, v2};

mod accounts;
mod events;
mod frozen;
pub(crate) use events::fee_event;
mod claims;
mod offers;
mod paths;
mod pools;
mod sponsors;
mod trust;
use sponsors::subentries;
use trust::{issuer, line_asset};

type Code<T> = Result<T, T>;
fn ensure<T>(ok: bool, err: T) -> Result<(), T> {
    ok.then_some(()).ok_or(err)
}
fn complete<T>(r: Code<T>, wrap: fn(T) -> R) -> OpResult {
    r.map(wrap).map_err(|e| bad(wrap(e)))
}

pub(crate) fn apply(x: &mut Execution, a: &AccountId, op: &Op) -> OpResult {
    match op {
        Op::CreateAccount(o) => complete(accounts::create(x, a, o), R::CreateAccount),
        Op::AccountMerge(d) => complete(accounts::merge(x, a, d), R::AccountMerge),
        Op::BumpSequence(o) => complete(accounts::bump(x, a, o), R::BumpSequence),
        Op::ManageData(o) => complete(accounts::data(x, a, o), R::ManageData),
        Op::SetOptions(o) => complete(accounts::options(x, a, o), R::SetOptions),
        Op::Inflation => Err(Box::new(OperationResult::OpNotSupported)),
        Op::Payment(o) => complete(trust::pay(x, a, o), R::Payment),
        Op::ChangeTrust(o) => complete(trust::change(x, a, o), R::ChangeTrust),
        Op::AllowTrust(o) => complete(trust::allow(x, a, o), R::AllowTrust),
        Op::SetTrustLineFlags(o) => complete(trust::flags(x, a, o), R::SetTrustLineFlags),
        Op::Clawback(o) => complete(trust::claw(x, a, o), R::Clawback),
        _ => other(x, a, op),
    }
}
fn other(x: &mut Execution, a: &AccountId, op: &Op) -> OpResult {
    match op {
        Op::CreateClaimableBalance(o) => {
            complete(claims::create(x, a, o), R::CreateClaimableBalance)
        }
        Op::ClaimClaimableBalance(o) => {
            complete(claims::claim(x, a, &o.balance_id), R::ClaimClaimableBalance)
        }
        Op::ClawbackClaimableBalance(o) => complete(
            claims::claw(x, a, &o.balance_id),
            R::ClawbackClaimableBalance,
        ),
        Op::BeginSponsoringFutureReserves(o) => complete(
            sponsors::begin(x, a, &o.sponsored_id),
            R::BeginSponsoringFutureReserves,
        ),
        Op::EndSponsoringFutureReserves => {
            complete(sponsors::end(x, a), R::EndSponsoringFutureReserves)
        }
        Op::RevokeSponsorship(o) => complete(sponsors::revoke(x, a, o), R::RevokeSponsorship),
        Op::LiquidityPoolDeposit(o) => complete(pools::deposit(x, a, o), R::LiquidityPoolDeposit),
        Op::LiquidityPoolWithdraw(o) => {
            complete(pools::withdraw(x, a, o), R::LiquidityPoolWithdraw)
        }
        Op::PathPaymentStrictReceive(o) => {
            complete(paths::receive(x, a, o), R::PathPaymentStrictReceive)
        }
        Op::PathPaymentStrictSend(o) => complete(paths::send(x, a, o), R::PathPaymentStrictSend),
        _ => offers::manage(x, a, op),
    }
}
impl Book {
    fn owner(&self, id: &AccountId) -> AccountEntry {
        self.account(id).expect("validated operation source")
    }
    fn save(&mut self, a: AccountEntry) {
        self.put(LedgerEntryData::Account(a))
    }
}
