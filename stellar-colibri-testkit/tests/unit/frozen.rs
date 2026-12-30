use super::*;
use ConfigSettingEntry as C;
use ledger::account_key;

pub(super) fn entries(keys: &[LedgerKey]) -> ConfigSettingEntry {
    C::FrozenLedgerKeys(FrozenLedgerKeys {
        keys: list(
            keys.iter()
                .map(|key| EncodedLedgerKey(bytes(key).try_into().unwrap()))
                .collect(),
        ),
    })
}
fn permit(e: &StellarEnv, tx: &TransactionEnvelope) {
    let hash = tx.hash(e.state().network_id()).unwrap();
    e.configure(C::FreezeBypassTxs(FreezeBypassTxs {
        tx_hashes: list(vec![Hash(hash)]),
    }))
    .unwrap();
}

#[test]
fn account_sources_destinations_and_independent_fee_bump_hashes() {
    let e = env();
    let src = account_key(&id(2));
    e.configure(entries(std::slice::from_ref(&src))).unwrap();
    for op in [
        xlm(2, 1),
        create(2, 10_000_000),
        Op::AccountMerge(id(2).into()),
        revoke(src),
        Op::RevokeSponsorship(RevokeSponsorshipOp::Signer(RevokeSponsorshipOpSigner {
            account_id: id(2),
            signer_key: SignerKey::Ed25519(pk(3)),
        })),
    ] {
        rejected(&e, signed(&e, 1, op), Tr::TxFrozenKeyAccessed);
    }
    let other = build(&e, 1, vec![from(2, xlm(3, 1))]);
    rejected(
        &e,
        sign(&e, unsigned(other), &[1, 2]),
        Tr::TxFrozenKeyAccessed,
    );
    let t = signed(&e, 2, xlm(3, 1));
    rejected(&e, t.clone(), Tr::TxFrozenKeyAccessed);
    let bump = queue::bump(&e, &t, 4, 500);
    let Admission::Error(_, r) = e.submit(bump.clone()).unwrap() else {
        panic!()
    };
    let Tr::TxFeeBumpInnerFailed(inner) = r.result else {
        panic!()
    };
    assert_eq!(
        inner.result.result,
        InnerTransactionResultResult::TxFrozenKeyAccessed
    );
    permit(&e, &t);
    assert!(e.execute(bump).unwrap().is_success());
    let regular = signed(&e, 1, xlm(4, 1));
    let bump = queue::bump(&e, &regular, 2, 500);
    rejected(&e, bump.clone(), Tr::TxFrozenKeyAccessed);
    permit(&e, &bump);
    assert!(e.execute(bump).unwrap().is_success());
    e.set_mode(CloseMode::Manual);
    e.submit(signed(&e, 3, xlm(1, 17))).unwrap();
    assert!(e.configure(entries(&[account_key(&id(3))])).is_err());
    assert!(e.close_ledger().unwrap()[0].is_success());
}

#[test]
fn both_asset_widths_and_operation_specific_accesses() {
    let e = env();
    let usd = usd();
    let eur = eur();
    e.configure(entries(&[
        key_line(2, line(usd.clone())),
        key_line(2, line(eur.clone())),
    ]))
    .unwrap();
    for op in [
        allow(2, usd.clone(), 1),
        allow(2, eur.clone(), 1),
        flags(2, 1, 0),
        pay(2, usd.clone(), 1),
        Op::Clawback(ClawbackOp {
            from: id(2).into(),
            asset: usd.clone(),
            amount: 2,
        }),
    ] {
        rejected(&e, signed(&e, 1, op), Tr::TxFrozenKeyAccessed);
    }
    for op in [
        change(usd.clone(), 1),
        change(eur, 2),
        pay(3, usd.clone(), 1),
        Op::CreateClaimableBalance(CreateClaimableBalanceOp {
            asset: usd.clone(),
            ..Default::default()
        }),
        Op::CreatePassiveSellOffer(CreatePassiveSellOfferOp {
            selling: usd.clone(),
            ..Default::default()
        }),
        Op::ManageSellOffer(ManageSellOfferOp {
            selling: usd.clone(),
            ..Default::default()
        }),
        Op::ManageBuyOffer(ManageBuyOfferOp {
            buying: usd.clone(),
            ..Default::default()
        }),
        Op::PathPaymentStrictSend(PathPaymentStrictSendOp {
            send_asset: usd.clone(),
            ..Default::default()
        }),
        Op::PathPaymentStrictReceive(PathPaymentStrictReceiveOp {
            dest_asset: usd,
            destination: id(2).into(),
            ..Default::default()
        }),
    ] {
        rejected(&e, signed(&e, 2, op), Tr::TxFrozenKeyAccessed);
    }
    // A frozen trustline does not block a native transfer.
    ok(&e, 2, xlm(1, 1));
    assert_eq!(
        failed(&e, 3, change(Asset::Native, 2)),
        R::ChangeTrust(ChangeTrustResult::Malformed)
    );
}

#[test]
fn footprint_including_read_only_is_checked() {
    let e = env();
    let key = ledger::account_key(&id(3));
    for ro in [true, false] {
        let (body, mut data) = contracts::prepared(&e, contracts::upload(contracts::COUNTER));
        if ro {
            data.resources.footprint.read_only = list(vec![key.clone()]);
        } else {
            let mut keys = data.resources.footprint.read_write.to_vec();
            keys.push(key.clone());
            data.resources.footprint.read_write = list(keys);
        }
        let mut tx = build(&e, 1, vec![op(body)]);
        tx.fee += data.resource_fee as u32;
        tx.ext = TransactionExt::V1(data);
        e.configure(entries(std::slice::from_ref(&key))).unwrap();
        rejected(&e, sign(&e, unsigned(tx), &[1]), Tr::TxFrozenKeyAccessed);
    }
    ok(&e, 1, data(Some(5)));
    let (body, data) = contracts::prepared(&e, contracts::upload(contracts::COUNTER));
    assert!(contracts::apply(&e, body, data).is_success());
}
