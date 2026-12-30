use super::*;
use std::collections::BTreeSet;

mod stages;

// Core v30 Peer.h gives each phase half of the four MiB transaction set.
const MAX_BYTES: u32 = 2 << 20;

#[derive(Clone, Copy)]
struct Space([u32; 6]);

impl Space {
    fn contains(self, needed: Self) -> bool {
        self.0
            .into_iter()
            .zip(needed.0)
            .all(|(free, cost)| free >= cost)
    }

    fn spend(&mut self, used: Self) {
        for (free, cost) in self.0.iter_mut().zip(used.0) {
            *free -= cost;
        }
    }
}

struct LimitsPerLedger {
    classic: Space,
    dex: u32,
    soroban: Space,
    instructions: u64,
    clusters: u32,
}

impl LimitsPerLedger {
    fn new(book: &Book, cfg: &EnvConfig) -> Self {
        let mut limits = Self {
            classic: Space([book.header.max_tx_set_size, MAX_BYTES, 0, 0, 0, 0]),
            dex: cfg.surge.dex_operations.unwrap_or(u32::MAX),
            soroban: Space([0; 6]),
            instructions: 0,
            clusters: 0,
        };
        for c in ConfigSettingId::VARIANTS
            .into_iter()
            .filter_map(|id| book.setting(id))
        {
            use ConfigSettingEntry as C;
            match c {
                C::ContractExecutionLanes(v) => limits.soroban.0[0] = v.ledger_max_tx_count,
                C::ContractBandwidthV0(v) => {
                    limits.soroban.0[1] = v.ledger_max_txs_size_bytes.min(MAX_BYTES)
                }
                C::ContractLedgerCostV0(v) => limits.soroban.0[2..].copy_from_slice(&[
                    v.ledger_max_disk_read_bytes,
                    v.ledger_max_write_bytes,
                    v.ledger_max_disk_read_entries,
                    v.ledger_max_write_ledger_entries,
                ]),
                C::ContractComputeV0(v) => {
                    limits.instructions = v.ledger_max_instructions.max(0) as u64
                }
                C::ContractParallelComputeV0(v) => {
                    limits.clusters = v.ledger_max_dependent_tx_clusters
                }
                _ => {}
            }
        }
        limits
    }
}

impl Candidate {
    fn inclusion(&self) -> i64 {
        self.bid.saturating_sub(self.resource)
    }

    // Compare integer ratios exactly, even for fee bumps near i64::MAX.
    pub(super) fn scaled(&self, other: &Self) -> i128 {
        i128::from(self.inclusion()) * i128::from(other.count)
    }

    fn dex(&self) -> bool {
        use OperationBody as Op;
        self.v1.tx.operations.iter().any(|op| {
            matches!(
                op.body,
                Op::ManageSellOffer(_)
                    | Op::ManageBuyOffer(_)
                    | Op::CreatePassiveSellOffer(_)
                    | Op::PathPaymentStrictReceive(_)
                    | Op::PathPaymentStrictSend(_)
            )
        })
    }

    fn demand(&self) -> Space {
        // Fee bumps take another operation slot. For packing Core uses the inner envelope's size.
        let size = self.metered_size();
        let tx = &self.v1.tx;
        let mut cost = [self.count, size, 0, 0, 0, 0];
        if let TransactionExt::V1(data) = &tx.ext {
            let r = soroban::charges(data, tx, size, 0);
            cost[2..].copy_from_slice(&[
                r.disk_read_bytes,
                r.write_bytes,
                r.disk_read_entries,
                r.write_entries,
            ]);
        }
        Space(cost)
    }

    pub(super) fn fits(&self, book: &Book, cfg: &EnvConfig) -> Result<(), Tr> {
        let limits = LimitsPerLedger::new(book, cfg);
        let demand = self.demand();
        match &self.v1.tx.ext {
            TransactionExt::V0 => {
                if !limits.classic.contains(demand) || (self.dex() && self.count > limits.dex) {
                    return Err(Tr::TxMalformed);
                }
            }
            TransactionExt::V1(d) => {
                if !limits.soroban.contains(demand)
                    || limits.clusters == 0
                    || u64::from(d.resources.instructions) > limits.instructions
                {
                    return Err(Tr::TxSorobanInvalid);
                }
            }
        }
        Ok(())
    }
}

fn classic_prices(
    candidates: &[Candidate],
    mut left: Space,
    mut dex_left: u32,
    base: i64,
) -> Vec<Option<i64>> {
    let mut full = false;
    let mut dex_full = false;
    let mut lowest = i64::MAX;
    let mut dex_lowest = i64::MAX;
    let mut winners = vec![];
    for c in candidates {
        let dex = c.dex();
        let request = c.demand();
        if dex && c.count > dex_left {
            dex_full = true;
            winners.push(None);
        } else if !left.contains(request) {
            full = true;
            winners.push(None);
        } else {
            let bid = c.inclusion() / i64::from(c.count);
            left.spend(request);
            lowest = lowest.min(bid);
            if dex {
                dex_left -= c.count;
                dex_lowest = dex_lowest.min(bid);
            }
            winners.push(Some(dex));
        }
    }
    let ordinary = if full { base.max(lowest) } else { base };
    let dex = if dex_full {
        ordinary.max(dex_lowest)
    } else {
        ordinary
    };
    winners
        .into_iter()
        .map(|win| win.map(|restricted| if restricted { dex } else { ordinary }))
        .collect()
}

impl State {
    pub(crate) fn check_pending_limits(&self, book: &Book) -> EnvResult<()> {
        for env in &self.queue {
            let candidate = Candidate::new(self, env.clone());
            candidate
                .check_frozen(book)
                .map_err(|_| invalid("queued transaction accesses frozen key"))?;
            candidate
                .fits(book, &self.cfg)
                .map_err(|_| invalid("queued transaction exceeds ledger limits"))?;
        }
        Ok(())
    }

    pub(super) fn select(&mut self) -> Vec<Candidate> {
        if self.queue.is_empty() {
            return vec![];
        }
        let limits = LimitsPerLedger::new(&self.book, &self.cfg);
        let base = i64::from(self.cfg.base_fee);
        let mut ranked = std::mem::take(&mut self.queue)
            .into_iter()
            .enumerate()
            .map(|(i, env)| {
                let mut c = Candidate::new(self, env);
                c.order = i;
                c
            })
            .collect::<Vec<_>>();
        // Stable sorting makes equal bids deterministic for tests.
        ranked.sort_by(|a, b| b.scaled(a).cmp(&a.scaled(b)));
        let jobs = ranked
            .iter()
            .filter_map(|c| match &c.v1.tx.ext {
                TransactionExt::V0 => None,
                TransactionExt::V1(data) => Some(stages::Job {
                    bid: c.inclusion(),
                    count: c.count,
                    demand: c.demand(),
                    data,
                }),
            })
            .collect::<Vec<_>>();
        let prices = stages::prices(&jobs, &limits, base);
        let (smart, classic): (Vec<_>, Vec<_>) = ranked
            .into_iter()
            .partition(|c| matches!(c.v1.tx.ext, TransactionExt::V1(_)));
        let ordinary = classic_prices(&classic, limits.classic, limits.dex, base);
        let ordinary = ordinary
            .into_iter()
            .map(|rate| rate.map(|fee| (fee, (0, 0))));
        let mut admitted = Vec::new();
        let mut pending = Vec::new();
        for (mut c, rate) in classic
            .into_iter()
            .zip(ordinary)
            .chain(smart.into_iter().zip(prices))
        {
            if let Some((rate, placement)) = rate {
                c.placement = placement;
                c.price = rate.saturating_mul(i64::from(c.count));
                admitted.push(c);
            } else {
                pending.push((c.order, c.envelope));
            }
        }
        // Apply in original queue order within each phase and dependency group.
        admitted.sort_by_key(|c| {
            (
                matches!(c.v1.tx.ext, TransactionExt::V1(_)),
                c.placement,
                c.order,
            )
        });
        pending.sort_by_key(|(i, _)| *i);
        self.queue = pending.into_iter().map(|(_, e)| e).collect();
        admitted
    }
}
