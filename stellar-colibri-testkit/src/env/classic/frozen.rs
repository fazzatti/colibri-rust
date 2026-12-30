//! Protocol 30 frozen ledger keys (CAP-77). Admission checks only explicit
//! keys. Pool assets, claimable balances and existing offers need ledger state.
use super::*;
use ledger::account_key;
use trust::trust_key;

impl Book {
    pub(crate) fn has_frozen(&self) -> bool {
        matches!(self.setting(ConfigSettingId::FrozenLedgerKeys),
            Some(ConfigSettingEntry::FrozenLedgerKeys(set)) if !set.keys.is_empty())
    }

    pub(crate) fn frozen(&self, key: &LedgerKey) -> bool {
        let Some(ConfigSettingEntry::FrozenLedgerKeys(set)) =
            self.setting(ConfigSettingId::FrozenLedgerKeys)
        else {
            return false;
        };
        let encoded = bytes(key);
        set.keys.iter().any(|k| k.0.as_slice() == encoded)
    }

    pub(crate) fn bypasses(&self, id: [u8; 32]) -> bool {
        matches!(self.setting(ConfigSettingId::FreezeBypassTxs),
            Some(ConfigSettingEntry::FreezeBypassTxs(set)) if set.tx_hashes.contains(&Hash(id)))
    }

    pub(super) fn frozen_credit(&self, id: &AccountId, asset: &Asset) -> bool {
        *asset != Asset::Native && self.frozen(&trust_key(id, &line_asset(asset)))
    }

    pub(super) fn frozen_balance(&self, id: &AccountId, asset: &Asset) -> bool {
        if *asset == Asset::Native {
            self.frozen(&account_key(id))
        } else {
            self.frozen_credit(id, asset)
        }
    }

    pub(super) fn frozen_assets(&self, id: &AccountId, a: &Asset, b: &Asset) -> bool {
        self.frozen_credit(id, a) || self.frozen_credit(id, b)
    }

    pub(super) fn frozen_maker(&self, row: &OfferEntry) -> bool {
        self.frozen(&account_key(&row.seller_id))
            || self.frozen_assets(&row.seller_id, &row.selling, &row.buying)
    }

    fn frozen_transfer(
        &self,
        src: &AccountId,
        send: &Asset,
        dest: &MuxedAccount,
        receive: &Asset,
    ) -> bool {
        self.frozen_credit(src, send) || self.frozen_balance(&dest.clone().account_id(), receive)
    }

    fn frozen_line(&self, id: &AccountId, line: &ChangeTrustAsset) -> bool {
        let asset = match line {
            ChangeTrustAsset::CreditAlphanum4(a) => TrustLineAsset::CreditAlphanum4(a.clone()),
            ChangeTrustAsset::CreditAlphanum12(a) => TrustLineAsset::CreditAlphanum12(a.clone()),
            _ => return false,
        };
        self.frozen(&trust_key(id, &asset))
    }

    fn frozen_management(&self, id: &AccountId, op: &Op) -> bool {
        match op {
            Op::ChangeTrust(o) => self.frozen_line(id, &o.line),
            Op::AllowTrust(o) => {
                self.frozen_credit(&o.trustor, &trust::allowed_asset(id, &o.asset))
            }
            Op::SetTrustLineFlags(o) => self.frozen_credit(&o.trustor, &o.asset),
            Op::Clawback(o) => self.frozen_credit(&o.from.clone().account_id(), &o.asset),
            Op::CreateClaimableBalance(o) => self.frozen_credit(id, &o.asset),
            Op::RevokeSponsorship(RevokeSponsorshipOp::LedgerEntry(k)) => self.frozen(k),
            Op::RevokeSponsorship(RevokeSponsorshipOp::Signer(s)) => {
                self.frozen(&account_key(&s.account_id))
            }
            _ => false,
        }
    }

    pub(crate) fn frozen_operation(&self, id: &AccountId, op: &Op) -> bool {
        match op {
            Op::CreateAccount(o) => self.frozen(&account_key(&o.destination)),
            Op::AccountMerge(d) => self.frozen(&account_key(&d.clone().account_id())),
            Op::Payment(o) => self.frozen_transfer(id, &o.asset, &o.destination, &o.asset),
            Op::PathPaymentStrictSend(o) => {
                self.frozen_transfer(id, &o.send_asset, &o.destination, &o.dest_asset)
            }
            Op::PathPaymentStrictReceive(o) => {
                self.frozen_transfer(id, &o.send_asset, &o.destination, &o.dest_asset)
            }
            Op::ManageSellOffer(o) => self.frozen_assets(id, &o.selling, &o.buying),
            Op::ManageBuyOffer(o) => self.frozen_assets(id, &o.selling, &o.buying),
            Op::CreatePassiveSellOffer(o) => self.frozen_assets(id, &o.selling, &o.buying),
            _ => self.frozen_management(id, op),
        }
    }
}
