//! CAP-0067 balance movement and fee events.
use super::*;

fn symbol(s: &str) -> ScVal {
    ScVal::Symbol(ScSymbol(s.try_into().expect("event symbol")))
}
fn amount(n: i64) -> ScVal {
    ScVal::I128(Int128Parts {
        hi: n >> 63,
        lo: n as u64,
    })
}
fn asset_name(asset: &Asset) -> ScVal {
    let name = match asset {
        Asset::Native => "native".to_owned(),
        Asset::CreditAlphanum4(a) => format!(
            "{}:{}",
            String::from_utf8_lossy(&a.asset_code.0).trim_end_matches('\0'),
            a.issuer
        ),
        Asset::CreditAlphanum12(a) => format!(
            "{}:{}",
            String::from_utf8_lossy(&a.asset_code.0).trim_end_matches('\0'),
            a.issuer
        ),
    };
    ScVal::String(ScString(name.try_into().expect("asset identifier")))
}
fn event(network: [u8; 32], asset: &Asset, topics: Vec<ScVal>, data: ScVal) -> ContractEvent {
    let cid = ContractId(hash(&HashIdPreimage::ContractId(
        HashIdPreimageContractId {
            network_id: Hash(network),
            contract_id_preimage: ContractIdPreimage::Asset(asset.clone()),
        },
    )));
    ContractEvent {
        contract_id: Some(cid),
        type_: ContractEventType::Contract,
        body: ContractEventBody::V0(ContractEventV0 {
            topics: list(topics),
            data,
        }),
        ..Default::default()
    }
}
pub(crate) fn fee_event(
    network: [u8; 32],
    payer: &AccountId,
    n: i64,
    stage: TransactionEventStage,
) -> TransactionEvent {
    TransactionEvent {
        stage,
        event: event(
            network,
            &Asset::Native,
            vec![
                symbol("fee"),
                ScVal::Address(ScAddress::Account(payer.clone())),
            ],
            amount(n),
        ),
    }
}
fn memo(dest: &MuxedAccount, m: &Memo) -> Option<ScVal> {
    if let MuxedAccount::MuxedEd25519(d) = dest {
        return Some(ScVal::U64(d.id));
    }
    match m {
        Memo::None => None,
        Memo::Id(n) => Some(ScVal::U64(*n)),
        Memo::Hash(h) | Memo::Return(h) => Some(ScVal::Bytes(ScBytes(
            h.0.to_vec().try_into().expect("memo hash"),
        ))),
        Memo::Text(t) => Some(ScVal::String(ScString(
            t.to_vec().try_into().expect("memo text"),
        ))),
    }
}
fn data(n: i64, id: Option<ScVal>) -> ScVal {
    let Some(v) = id else { return amount(n) };
    ScVal::Map(Some(ScMap(list(vec![
        ScMapEntry {
            key: symbol("amount"),
            val: amount(n),
        },
        ScMapEntry {
            key: symbol("to_muxed_id"),
            val: v,
        },
    ]))))
}
impl Execution {
    pub(super) fn movement(
        &mut self,
        asset: &Asset,
        src: ScAddress,
        dst: ScAddress,
        n: i64,
        id: Option<ScVal>,
    ) {
        let issuer = issuer(asset).cloned().map(ScAddress::Account);
        let (topics, value) = if src != dst && issuer.as_ref() == Some(&src) {
            (vec![symbol("mint"), ScVal::Address(dst)], data(n, id))
        } else if src != dst && issuer.as_ref() == Some(&dst) {
            (vec![symbol("burn"), ScVal::Address(src)], amount(n))
        } else {
            (
                vec![symbol("transfer"), ScVal::Address(src), ScVal::Address(dst)],
                data(n, id),
            )
        };
        self.asset_event(asset, topics, value)
    }
    fn asset_event(&mut self, asset: &Asset, mut topics: Vec<ScVal>, value: ScVal) {
        topics.push(asset_name(asset));
        self.events.push(event(self.network, asset, topics, value))
    }
    pub(super) fn transfer(&mut self, asset: &Asset, src: ScAddress, dst: &MuxedAccount, n: i64) {
        self.movement(
            asset,
            src,
            ScAddress::Account(dst.clone().account_id()),
            n,
            memo(dst, &self.tx.memo),
        )
    }
    pub(super) fn claw_event(&mut self, asset: &Asset, src: ScAddress, n: i64) {
        self.asset_event(
            asset,
            vec![symbol("clawback"), ScVal::Address(src)],
            amount(n),
        )
    }
    pub(super) fn authorized(&mut self, asset: &Asset, id: &AccountId, previous: u32, flags: u32) {
        if (previous ^ flags) & 1 != 0 {
            self.asset_event(
                asset,
                vec![
                    symbol("set_authorized"),
                    ScVal::Address(ScAddress::Account(id.clone())),
                ],
                ScVal::Bool(flags & 1 != 0),
            )
        }
    }
    pub(crate) fn trades(&mut self, id: &AccountId, claims: &[ClaimAtom]) {
        let taker = ScAddress::Account(id.clone());
        for claim in claims {
            let (maker, sold, n, bought, m) = match claim {
                ClaimAtom::OrderBook(c) => (
                    ScAddress::Account(c.seller_id.clone()),
                    &c.asset_sold,
                    c.amount_sold,
                    &c.asset_bought,
                    c.amount_bought,
                ),
                ClaimAtom::LiquidityPool(c) => (
                    ScAddress::LiquidityPool(c.liquidity_pool_id.clone()),
                    &c.asset_sold,
                    c.amount_sold,
                    &c.asset_bought,
                    c.amount_bought,
                ),
                ClaimAtom::V0(c) => (
                    ScAddress::Account(AccountId(PublicKey::PublicKeyTypeEd25519(
                        c.seller_ed25519.clone(),
                    ))),
                    &c.asset_sold,
                    c.amount_sold,
                    &c.asset_bought,
                    c.amount_bought,
                ),
            };
            self.movement(sold, maker.clone(), taker.clone(), n, None);
            self.movement(bought, taker.clone(), maker, m, None)
        }
    }
}
