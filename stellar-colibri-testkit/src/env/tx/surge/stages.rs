//! Select Soroban bids against both ledger-wide resources and per-stage CPU limits.
use super::*;
use std::cmp::Reverse;

pub(super) struct Job<'a> {
    pub bid: i64,
    pub count: u32,
    pub demand: Space,
    pub data: &'a SorobanTransactionData,
}

#[derive(Default)]
struct Cluster<'a> {
    cpu: u64,
    bin: usize,
    members: Vec<usize>,
    reads: BTreeSet<&'a LedgerKey>,
    writes: BTreeSet<&'a LedgerKey>,
}

impl<'a> Cluster<'a> {
    fn conflicts(&self, footprint: &LedgerFootprint) -> bool {
        footprint.read_only.iter().any(|k| self.writes.contains(k))
            || footprint
                .read_write
                .iter()
                .any(|k| self.writes.contains(k) || self.reads.contains(k))
    }

    fn merge(&mut self, other: Self) {
        self.members.extend(other.members);
        self.reads.extend(other.reads);
        self.writes.extend(other.writes);
    }
}

struct Stage<'a> {
    budget: u64,
    used: Vec<u64>,
    groups: Vec<Cluster<'a>>,
    compacted: bool,
}

fn first_fit(used: &mut [u64], budget: u64, cpu: u64) -> Option<usize> {
    let bin = used.iter().position(|n| n + cpu <= budget)?;
    used[bin] += cpu;
    Some(bin)
}

impl<'a> Stage<'a> {
    // Leave the old packing untouched on failure. Start with a cheap in-place attempt.
    fn assign(&mut self, merged: u64, conflicts: &[usize]) -> Option<usize> {
        let mut used = self.used.clone();
        for &i in conflicts {
            let group = &self.groups[i];
            used[group.bin] -= group.cpu;
        }
        if let Some(bin) = first_fit(&mut used, self.budget, merged) {
            self.used = used;
            return Some(bin);
        }
        if conflicts.is_empty() {
            if self.compacted {
                return None;
            }
            self.compacted = true;
        }
        // Repack in decreasing size order before discarding a bid due to fragmentation.
        let mut sizes = self
            .groups
            .iter()
            .enumerate()
            .filter(|(i, _)| conflicts.binary_search(i).is_err())
            .map(|(i, g)| (g.cpu, i))
            .collect::<Vec<_>>();
        sizes.push((merged, self.groups.len()));
        sizes.sort_by_key(|(cpu, _)| Reverse(*cpu));
        used.fill(0);
        let mut bins = vec![0; self.groups.len() + 1];
        for (cpu, i) in sizes {
            bins[i] = first_fit(&mut used, self.budget, cpu)?;
        }
        self.used = used;
        for (g, bin) in self.groups.iter_mut().zip(&bins) {
            g.bin = *bin;
        }
        bins.last().copied()
    }

    fn add(&mut self, i: usize, job: &Job<'a>) -> bool {
        let resources = &job.data.resources;
        let fp = &resources.footprint;
        let mut cpu = u64::from(resources.instructions);
        let mut conflicts = vec![];
        for (index, g) in self.groups.iter().enumerate() {
            if g.conflicts(fp) {
                conflicts.push(index);
                cpu += g.cpu;
            }
        }
        if cpu > self.budget {
            return false;
        }
        let Some(bin) = self.assign(cpu, &conflicts) else {
            return false;
        };
        let mut next = Cluster {
            cpu,
            bin,
            members: vec![i],
            reads: fp.read_only.iter().collect(),
            writes: fp.read_write.iter().collect(),
        };
        for index in conflicts.into_iter().rev() {
            next.merge(self.groups.swap_remove(index));
        }
        self.groups.push(next);
        true
    }
}

struct Plan {
    total: i128,
    stages: usize,
    placements: Vec<Option<(usize, usize)>>,
}

fn pack(jobs: &[Job<'_>], limits: &LimitsPerLedger, count: usize) -> Plan {
    let mut remaining = limits.soroban;
    let mut stages = (0..count)
        .map(|_| Stage {
            budget: limits.instructions / count as u64,
            used: vec![0; (limits.clusters as usize).min(jobs.len())],
            groups: vec![],
            compacted: false,
        })
        .collect::<Vec<_>>();
    let mut plan = Plan {
        total: 0,
        stages: 0,
        placements: vec![None; jobs.len()],
    };
    for (i, job) in jobs.iter().enumerate() {
        if remaining.contains(job.demand) && stages.iter_mut().any(|s| s.add(i, job)) {
            remaining.spend(job.demand);
            plan.total += i128::from(job.bid);
        }
    }
    for (stage, s) in stages.into_iter().enumerate() {
        for g in s.groups {
            plan.stages = stage + 1;
            for id in g.members {
                plan.placements[id] = Some((stage, g.bin));
            }
        }
    }
    plan
}

pub(super) fn prices(
    jobs: &[Job<'_>],
    limits: &LimitsPerLedger,
    base: i64,
) -> Vec<Option<(i64, (usize, usize))>> {
    if jobs.is_empty() {
        return vec![];
    }
    // Core v30 tries up to four stages and prefers the shortest plan within 0.1% of the best total bid.
    let mut options = vec![];
    for count in 1..=4 {
        let plan = pack(jobs, limits, count);
        if plan.placements.iter().all(Option::is_some) {
            return plan
                .placements
                .into_iter()
                .map(|p| p.map(|pos| (base, pos)))
                .collect();
        }
        options.push(plan);
    }
    let best = options
        .iter()
        .map(|p| p.total)
        .max()
        .expect("nonempty plans");
    let cutoff = best * 999 / 1000;
    let plan = options
        .into_iter()
        .filter(|p| p.total >= cutoff)
        .min_by_key(|p| p.stages)
        .expect("best plan qualifies");
    let rate = plan
        .placements
        .iter()
        .zip(jobs)
        .filter(|(position, _)| position.is_some())
        .map(|(_, job)| job.bid / i64::from(job.count))
        .min()
        .unwrap_or(base)
        .max(base);
    plan.placements
        .into_iter()
        .map(|p| p.map(|pos| (rate, pos)))
        .collect()
}
