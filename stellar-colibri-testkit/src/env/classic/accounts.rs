use super::*;
use SetOptionsResult as S;
pub(super) fn create(
    x: &mut Execution,
    id: &AccountId,
    o: &CreateAccountOp,
) -> Code<CreateAccountResult> {
    use CreateAccountResult::*;
    ensure(&o.destination != id && o.starting_balance >= 0, Malformed)?;
    ensure(x.book.account(&o.destination).is_none(), AlreadyExist)?;
    let mut a = x.book.owner(id);
    ensure(spendable(&a, &x.book) >= o.starting_balance, Underfunded)?;
    a.balance -= o.starting_balance;
    x.book.save(a);
    x.transfer(
        &Asset::Native,
        ScAddress::Account(id.clone()),
        &o.destination.clone().into(),
        o.starting_balance,
    );
    let new = x.book.new_account(&o.destination, o.starting_balance);
    x.book.save(new);
    x.add_reserve(&o.destination, &ledger::account_key(&o.destination), 0, 2)
        .ok_or(LowReserve)?;
    Ok(Success)
}
pub(super) fn merge(
    x: &mut Execution,
    id: &AccountId,
    muxed: &MuxedAccount,
) -> Code<AccountMergeResult> {
    let dest = &muxed.clone().account_id();
    use AccountMergeResult::*;
    ensure(dest != id, Malformed)?;
    let a = x.book.owner(id);
    let mut d = x.book.account(dest).ok_or(NoAccount)?;
    ensure(a.flags & 4 == 0, ImmutableSet)?;
    ensure(a.num_sub_entries == a.signers.len() as u32, HasSubEntries)?;
    ensure(v2(&a).num_sponsoring == 0, IsSponsor)?;
    ensure(a.seq_num.0 < (i64::from(x.book.seq()) << 32), SeqnumTooFar)?;
    d.balance = d
        .balance
        .checked_add(a.balance)
        .filter(|n| *n <= i64::MAX - liabilities(&d).buying)
        .ok_or(DestFull)?;
    x.transfer(
        &Asset::Native,
        ScAddress::Account(id.clone()),
        muxed,
        a.balance,
    );
    x.book.save(d);
    for sponsor in &v2(&a).signer_sponsoring_i_ds {
        x.book.release(sponsor.0.as_ref(), 1);
    }
    x.book.drop_entry(id, &ledger::account_key(id), 0, 2);
    Ok(Success(a.balance))
}
pub(super) fn bump(
    x: &mut Execution,
    id: &AccountId,
    o: &BumpSequenceOp,
) -> Code<BumpSequenceResult> {
    ensure(o.bump_to.0 >= 0, BumpSequenceResult::BadSeq)?;
    let a = x.book.owner(id);
    if a.seq_num < o.bump_to {
        x.book.sequence(a, o.bump_to.clone());
    }
    Ok(BumpSequenceResult::Success)
}
fn valid(s: &[u8]) -> bool {
    s.iter().all(|v| (32..=126).contains(v))
}
pub(super) fn data(x: &mut Execution, id: &AccountId, o: &ManageDataOp) -> Code<ManageDataResult> {
    use ManageDataResult::*;
    ensure(
        !o.data_name.0.is_empty() && valid(&o.data_name.0),
        InvalidName,
    )?;
    let key = LedgerKey::Data(LedgerKeyData {
        account_id: id.clone(),
        data_name: o.data_name.clone(),
    });
    let exists = x.book.entries.contains_key(&key);
    if let Some(v) = &o.data_value {
        x.book.put(LedgerEntryData::Data(DataEntry {
            account_id: id.clone(),
            data_name: o.data_name.clone(),
            data_value: v.clone(),
            ..Default::default()
        }));
        if !exists {
            x.add_reserve(id, &key, 1, 1).ok_or(LowReserve)?;
        }
    } else {
        ensure(exists, NameNotFound)?;
        x.book.drop_entry(id, &key, 1, 1);
    }
    Ok(Success)
}

fn flags(a: &mut AccountEntry, o: &SetOptionsOp) -> Result<(), S> {
    let (clear, set) = (
        o.clear_flags.unwrap_or_default(),
        o.set_flags.unwrap_or_default(),
    );
    ensure((clear | set) & !15 == 0, S::UnknownFlag)?;
    ensure(clear & set == 0, S::BadFlags)?;
    ensure(a.flags & 4 == 0 || (clear | set) == 0, S::CantChange)?;
    a.flags = (a.flags & !clear) | set;
    ensure(
        a.flags & 8 == 0 || a.flags & 2 != 0,
        S::AuthRevocableRequired,
    )
}
pub(super) fn options(x: &mut Execution, id: &AccountId, o: &SetOptionsOp) -> Code<S> {
    let mut a = x.book.owner(id);
    flags(&mut a, o)?;
    for (dest, value) in a.thresholds.0.iter_mut().zip([
        o.master_weight,
        o.low_threshold,
        o.med_threshold,
        o.high_threshold,
    ]) {
        if let Some(v) = value {
            *dest = v.try_into().map_err(|_| S::ThresholdOutOfRange)?
        }
    }
    if let Some(d) = &o.home_domain {
        ensure(valid(&d.0), S::InvalidHomeDomain)?;
        a.home_domain = d.clone();
    }
    if let Some(d) = &o.inflation_dest {
        ensure(x.book.account(d).is_some(), S::InvalidInflation)?;
        a.inflation_dest = Some(d.clone());
    }
    if let Some(s) = &o.signer {
        signer(x, &mut a, s)?;
    }
    x.book.save(a);
    Ok(S::Success)
}
fn signer(x: &mut Execution, a: &mut AccountEntry, s: &Signer) -> Result<(), S> {
    let PublicKey::PublicKeyTypeEd25519(pk) = &a.account_id.0;
    ensure(
        s.key != SignerKey::Ed25519(pk.clone()) && s.weight <= 255,
        S::BadSigner,
    )?;
    let mut list = a.signers.to_vec();
    match (list.binary_search_by(|v| v.key.cmp(&s.key)), s.weight) {
        (Ok(i), 0) => {
            x.book.remove_signer(a, i);
        }
        (Ok(i), _) => {
            list[i] = s.clone();
            a.signers = list.try_into().expect("existing signer");
        }
        (Err(_), 0) => {}
        (Err(i), _) => {
            let mut ext = v2(a);
            let mut ids = ext.signer_sponsoring_i_ds.to_vec();
            ids.resize(list.len(), SponsorshipDescriptor(None));
            list.insert(i, s.clone());
            a.signers = list.try_into().map_err(|_| S::TooManySigners)?;
            let source = x.sponsors.get(&a.account_id);
            ids.insert(i, SponsorshipDescriptor(source.cloned()));
            ext.signer_sponsoring_i_ds = ids.try_into().expect("one ID per signer");
            extension(a, ext);
            x.book.take_reserve(a, source, 1, 1).ok_or(S::LowReserve)?;
        }
    }
    Ok(())
}
impl Book {
    fn remove_signer(&mut self, a: &mut AccountEntry, i: usize) {
        let mut ext = v2(a);
        let mut ids = ext.signer_sponsoring_i_ds.to_vec();
        ids.resize(a.signers.len(), SponsorshipDescriptor(None));
        if let Some(payer) = ids.remove(i).0 {
            self.release(Some(&payer), 1);
            ext.num_sponsored = ext.num_sponsored.saturating_sub(1);
        }
        ext.signer_sponsoring_i_ds = ids.try_into().expect("bounded IDs");
        let mut signers = a.signers.to_vec();
        signers.remove(i);
        a.signers = signers.try_into().expect("bounded signers");
        a.num_sub_entries = a.num_sub_entries.saturating_sub(1);
        extension(a, ext);
    }
    pub(crate) fn consume_preauth(&mut self, id: &AccountId, hash: [u8; 32]) {
        let Some(mut a) = self.account(id) else {
            return;
        };
        if let Some(i) = a
            .signers
            .iter()
            .position(|s| s.key == SignerKey::PreAuthTx(Uint256(hash)))
        {
            self.remove_signer(&mut a, i);
            self.save(a);
        }
    }
}
