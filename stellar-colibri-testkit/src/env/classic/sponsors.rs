use super::*;
use RevokeSponsorshipResult as Rev;

pub(super) fn sponsor(e: &LedgerEntry) -> Option<&AccountId> {
    match &e.ext {
        LedgerEntryExt::V0 => None,
        LedgerEntryExt::V1(v) => v.sponsoring_id.0.as_ref(),
    }
}
pub(super) fn subentries(asset: &TrustLineAsset) -> u32 {
    if matches!(asset, TrustLineAsset::PoolShare(_)) {
        2
    } else {
        1
    }
}
pub(super) fn begin(
    x: &mut Execution,
    from: &AccountId,
    to: &AccountId,
) -> Code<BeginSponsoringFutureReservesResult> {
    use BeginSponsoringFutureReservesResult::*;
    ensure(from != to, Malformed)?;
    ensure(!x.sponsors.contains_key(to), AlreadySponsored)?;
    ensure(
        !x.sponsors.contains_key(from) && !x.sponsors.values().any(|p| p == to),
        Recursive,
    )?;
    x.sponsors.insert(to.clone(), from.clone());
    Ok(Success)
}
pub(super) fn end(x: &mut Execution, id: &AccountId) -> Code<EndSponsoringFutureReservesResult> {
    x.sponsors
        .remove(id)
        .map(|_| EndSponsoringFutureReservesResult::Success)
        .ok_or(EndSponsoringFutureReservesResult::NotSponsored)
}
impl Book {
    pub(super) fn mark(&mut self, key: &LedgerKey, payer: Option<AccountId>) {
        let e = Arc::make_mut(&mut self.entries)
            .get_mut(key)
            .expect("existing ledger entry");
        e.ext = LedgerEntryExt::V1(LedgerEntryExtensionV1 {
            sponsoring_id: SponsorshipDescriptor(payer),
            ..Default::default()
        });
        e.last_modified_ledger_seq = self.header.ledger_seq;
    }
    pub(super) fn pay_reserve(&mut self, id: &AccountId, n: u32) -> Option<()> {
        let mut a = self.account(id)?;
        let mut e = v2(&a);
        e.num_sponsoring = e.num_sponsoring.checked_add(n)?;
        extension(&mut a, e);
        (spendable(&a, self) >= 0).then_some(())?;
        self.save(a);
        Some(())
    }
    pub(super) fn release(&mut self, id: Option<&AccountId>, n: u32) {
        if let Some(mut a) = id.and_then(|id| self.account(id)) {
            let mut e = v2(&a);
            e.num_sponsoring = e.num_sponsoring.saturating_sub(n);
            extension(&mut a, e);
            self.save(a);
        }
    }
    pub(super) fn take_reserve(
        &mut self,
        a: &mut AccountEntry,
        payer: Option<&AccountId>,
        subs: u32,
        n: u32,
    ) -> Option<()> {
        a.num_sub_entries = a.num_sub_entries.checked_add(subs)?;
        if let Some(id) = payer {
            self.pay_reserve(id, n)?;
            let mut e = v2(a);
            e.num_sponsored = e.num_sponsored.checked_add(n)?;
            extension(a, e);
        }
        (a.num_sub_entries <= 1000 && spendable(a, self) >= 0).then_some(())
    }
    pub(super) fn drop_entry(&mut self, owner: &AccountId, key: &LedgerKey, subs: u32, n: u32) {
        let payer = self.entries.get(key).and_then(sponsor).cloned();
        self.release(payer.as_ref(), n);
        if subs > 0 {
            let mut a = self.owner(owner);
            a.num_sub_entries = a.num_sub_entries.saturating_sub(subs);
            if payer.is_some() {
                let mut e = v2(&a);
                e.num_sponsored = e.num_sponsored.saturating_sub(n);
                extension(&mut a, e);
            }
            self.save(a);
        }
        self.remove(key);
    }
}
impl Execution {
    pub(super) fn add_reserve(
        &mut self,
        id: &AccountId,
        key: &LedgerKey,
        subs: u32,
        n: u32,
    ) -> Option<()> {
        let mut a = self.book.owner(id);
        let payer = self.sponsors.get(id);
        self.book.take_reserve(&mut a, payer, subs, n)?;
        if payer.is_some() {
            self.book.mark(key, payer.cloned());
        }
        self.book.save(a);
        Some(())
    }
    fn move_reserve(
        &mut self,
        actor: &AccountId,
        owner: Option<&AccountId>,
        previous: Option<&AccountId>,
        n: u32,
    ) -> Result<Option<AccountId>, Rev> {
        ensure(previous.or(owner) == Some(actor), Rev::NotSponsor)?;
        let next = self
            .sponsors
            .get(actor)
            .filter(|p| Some(*p) != owner)
            .cloned();
        ensure(owner.is_some() || next.is_some(), Rev::OnlyTransferable)?;
        self.book.release(previous, n);
        if let Some(dest) = &next {
            self.book.pay_reserve(dest, n).ok_or(Rev::LowReserve)?;
        }
        if let Some(id) = owner {
            let mut a = self.book.owner(id);
            let mut e = v2(&a);
            if previous.is_some() {
                e.num_sponsored = e.num_sponsored.saturating_sub(n);
            }
            if next.is_some() {
                e.num_sponsored = e.num_sponsored.saturating_add(n);
            }
            extension(&mut a, e);
            ensure(spendable(&a, &self.book) >= 0, Rev::LowReserve)?;
            self.book.save(a);
        }
        Ok(next)
    }
}
fn change_entry(x: &mut Execution, id: &AccountId, k: &LedgerKey) -> Result<(), Rev> {
    let stored = x.book.entries.get(k).ok_or(Rev::DoesNotExist)?;
    let (owner, n) = match &stored.data {
        LedgerEntryData::Account(a) => (Some(a.account_id.clone()), 2),
        LedgerEntryData::Data(d) => (Some(d.account_id.clone()), 1),
        LedgerEntryData::Trustline(t) => (Some(t.account_id.clone()), subentries(&t.asset)),
        LedgerEntryData::Offer(o) => (Some(o.seller_id.clone()), 1),
        LedgerEntryData::ClaimableBalance(b) => (None, b.claimants.len() as u32),
        _ => return Err(Rev::Malformed),
    };
    let previous = sponsor(stored).cloned();
    let next = x.move_reserve(id, owner.as_ref(), previous.as_ref(), n)?;
    x.book.mark(k, next);
    Ok(())
}
pub(super) fn revoke(x: &mut Execution, id: &AccountId, o: &RevokeSponsorshipOp) -> Code<Rev> {
    match o {
        RevokeSponsorshipOp::LedgerEntry(k) => change_entry(x, id, k)?,
        RevokeSponsorshipOp::Signer(s) => {
            let a = x.book.account(&s.account_id).ok_or(Rev::DoesNotExist)?;
            let i = a
                .signers
                .iter()
                .position(|v| v.key == s.signer_key)
                .ok_or(Rev::DoesNotExist)?;
            let mut ids = v2(&a).signer_sponsoring_i_ds.to_vec();
            ids.resize(a.signers.len(), SponsorshipDescriptor(None));
            ids[i].0 = x.move_reserve(id, Some(&s.account_id), ids[i].0.as_ref(), 1)?;
            let mut a = x.book.owner(&s.account_id);
            let mut e = v2(&a);
            e.signer_sponsoring_i_ds = ids.try_into().expect("signer IDs");
            extension(&mut a, e);
            x.book.save(a);
        }
    }
    Ok(Rev::Success)
}
