use super::*;
use ed25519_dalek::{Signature as Sig, VerifyingKey};
pub(crate) fn v2(a: &AccountEntry) -> AccountEntryExtensionV2 {
    match &a.ext {
        AccountEntryExt::V1(AccountEntryExtensionV1 {
            ext: AccountEntryExtensionV1Ext::V2(e),
            ..
        }) => e.clone(),
        _ => Default::default(),
    }
}
pub(crate) fn liabilities(a: &AccountEntry) -> Liabilities {
    match &a.ext {
        AccountEntryExt::V0 => Liabilities::default(),
        AccountEntryExt::V1(e) => e.liabilities.clone(),
    }
}
pub(crate) fn extension(a: &mut AccountEntry, mut v: AccountEntryExtensionV2) {
    let mut ids = v.signer_sponsoring_i_ds.to_vec();
    ids.resize(a.signers.len(), SponsorshipDescriptor(None));
    v.signer_sponsoring_i_ds = ids.try_into().expect("signer count");
    a.ext = AccountEntryExt::V1(AccountEntryExtensionV1 {
        liabilities: liabilities(a),
        ext: AccountEntryExtensionV1Ext::V2(v),
    });
}
pub(crate) fn reserve(a: &AccountEntry, b: &Book) -> i64 {
    let ext = v2(a);
    (2i64 + i64::from(a.num_sub_entries) + i64::from(ext.num_sponsoring)
        - i64::from(ext.num_sponsored))
    .saturating_mul(i64::from(b.header.base_reserve))
}
pub(crate) fn spendable(a: &AccountEntry, b: &Book) -> i64 {
    a.balance
        .saturating_sub(reserve(a, b))
        .saturating_sub(liabilities(a).selling)
}
fn check_bounds(now: u64, min: u64, max: u64, exclusive: bool) -> Result<(), Tr> {
    if now < min {
        return Err(Tr::TxTooEarly);
    }
    if max != 0 && (now > max || (exclusive && now == max)) {
        return Err(Tr::TxTooLate);
    }
    Ok(())
}
fn check_age(v: &PreconditionsV2, a: &AccountEntry, b: &Book) -> Result<(), Tr> {
    let last = match v2(a).ext {
        AccountEntryExtensionV2Ext::V3(l) => l,
        AccountEntryExtensionV2Ext::V0 => Default::default(),
    };
    if b.seq().saturating_sub(last.seq_ledger) < v.min_seq_ledger_gap
        || b.now().saturating_sub(last.seq_time.0) < v.min_seq_age.0
    {
        return Err(Tr::TxBadMinSeqAgeOrGap);
    }
    if let Some(l) = &v.ledger_bounds {
        check_bounds(
            b.seq().into(),
            l.min_ledger.into(),
            l.max_ledger.into(),
            true,
        )?;
    }
    Ok(())
}
pub(super) fn preconditions(tx: &Transaction, a: &AccountEntry, b: &Book) -> Result<(), Tr> {
    let (bounds, minimum) = match &tx.cond {
        Preconditions::None => (None, None),
        Preconditions::Time(t) => (Some(t), None),
        Preconditions::V2(v) => {
            check_age(v, a, b)?;
            (v.time_bounds.as_ref(), v.min_seq_num.as_ref())
        }
    };
    if let Some(t) = bounds {
        check_bounds(b.now(), t.min_time.0, t.max_time.0, false)?;
    }
    let seq = tx.seq_num.0;
    let allowed = minimum
        .map(|m| a.seq_num >= *m)
        .unwrap_or(a.seq_num.0.checked_add(1) == Some(seq));
    if !allowed || seq <= a.seq_num.0 {
        return Err(Tr::TxBadSeq);
    }
    Ok(())
}
fn threshold(body: &OperationBody) -> usize {
    use OperationBody::*;
    match body {
        AllowTrust(_) | BumpSequence(_) | SetTrustLineFlags(_) | Inflation => 1,
        AccountMerge(_) => 3,
        SetOptions(o)
            if [
                o.master_weight,
                o.low_threshold,
                o.med_threshold,
                o.high_threshold,
            ]
            .iter()
            .any(Option::is_some)
                || o.signer.is_some() =>
        {
            3
        }
        _ => 2,
    }
}
fn tail(b: &[u8]) -> [u8; 4] {
    let mut h = [0; 4];
    let s = &b[b.len().saturating_sub(4)..];
    h[..s.len()].copy_from_slice(s);
    h
}
fn check_ed(key: &Uint256, payload: &[u8], hint: [u8; 4], sig: &DecoratedSignature) -> bool {
    let Ok(key) = VerifyingKey::from_bytes(&key.0) else {
        return false;
    };
    let Ok(s) = Sig::from_slice(&sig.signature.0) else {
        return false;
    };
    sig.hint.0 == hint && key.verify_strict(payload, &s).is_ok()
}
struct Proofs<'a> {
    id: &'a [u8; 32],
    signatures: &'a [DecoratedSignature],
    used: u32,
}
impl Proofs<'_> {
    fn matches(&mut self, test: impl Fn(&DecoratedSignature) -> bool) -> bool {
        if let Some(i) = self.signatures.iter().position(test) {
            self.used |= 1 << i;
            true
        } else {
            false
        }
    }
    fn has(&mut self, key: &SignerKey) -> bool {
        let id = self.id;
        match key {
            SignerKey::Ed25519(k) => self.matches(|sig| check_ed(k, id, tail(&k.0), sig)),
            SignerKey::HashX(k) => {
                self.matches(|sig| sig.hint.0 == tail(&k.0) && digest(&sig.signature.0) == k.0)
            }
            SignerKey::Ed25519SignedPayload(p) => {
                let mut h = tail(&p.ed25519.0);
                for (v, s) in h.iter_mut().zip(tail(&p.payload)) {
                    *v ^= s
                }
                self.matches(|sig| check_ed(&p.ed25519, &p.payload, h, sig))
            }
            SignerKey::PreAuthTx(k) => k.0 == *id,
        }
    }
    fn verify(&mut self, a: &AccountEntry, n: usize) -> Result<(), Tr> {
        let PublicKey::PublicKeyTypeEd25519(pk) = &a.account_id.0;
        let master = Signer {
            key: SignerKey::Ed25519(pk.clone()),
            weight: u32::from(a.thresholds.0[0]),
        };
        let mut weight = 0;
        for signer in std::iter::once(&master).chain(a.signers.iter()) {
            if signer.weight > 0 && self.has(&signer.key) {
                weight += signer.weight.min(255);
            }
            if weight >= u32::from(a.thresholds.0[n]).max(1) {
                return Ok(());
            }
        }
        Err(Tr::TxBadAuth)
    }
    fn complete(self) -> Result<(), Tr> {
        (self.used.count_ones() as usize == self.signatures.len())
            .then_some(())
            .ok_or(Tr::TxBadAuthExtra)
    }
}
pub(super) fn authorize(
    book: &Book,
    c: &Candidate,
    source_account: &AccountEntry,
) -> Result<AccountEntry, Tr> {
    let mut payer = source_account.clone();
    if let TransactionEnvelope::TxFeeBump(e) = &c.envelope {
        let mut outer = Proofs {
            id: &c.id,
            signatures: &e.signatures,
            used: 0,
        };
        payer = book.account(&c.payer).ok_or(Tr::TxNoAccount)?;
        outer.verify(&payer, 1)?;
        outer.complete()?;
    }
    let tx = &c.v1.tx;
    let mut p = Proofs {
        id: &c.inner_id,
        signatures: &c.v1.signatures,
        used: 0,
    };
    p.verify(source_account, 1)?;
    for op in &tx.operations {
        let id = source(op, tx);
        let a = book
            .account(&id)
            .unwrap_or_else(|| book.new_account(&id, 0));
        p.verify(&a, threshold(&op.body))?;
    }
    if let Preconditions::V2(v) = &tx.cond {
        if v.extra_signers.len() == 2 && v.extra_signers[0] == v.extra_signers[1] {
            return Err(Tr::TxMalformed);
        }
        if !v.extra_signers.iter().all(|k| p.has(k)) {
            return Err(Tr::TxBadAuth);
        }
    }
    p.complete().map(|()| payer)
}
