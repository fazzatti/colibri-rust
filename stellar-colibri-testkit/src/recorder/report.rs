use super::*;
use std::collections::HashMap;

/// Consolidate snapshots using append order, preserving the first position of each
/// record. Missing or duplicated sequence numbers and foreign runs are errors.
pub fn merge_fragments(run_id: &str, fragments: &[String]) -> Result<RecorderReport> {
    let mut report = RecorderReport::empty(run_id);
    let mut sequence = HashMap::new();
    let mut indices: HashMap<String, usize> = HashMap::new();
    for raw in fragments {
        let mut lines = raw.split('\n').peekable();
        while let Some(line) = lines.next() {
            if line.trim().is_empty() {
                continue;
            }
            let event: JournalEvent = match serde_json::from_str(line) {
                Ok(event) => event,
                Err(e) if lines.peek().is_none() && e.is_eof() => {
                    report.diagnostic("Truncated final journal entry. Evidence is incomplete.");
                    continue;
                }
                Err(e) => return Err(TTO_REC_002.caused_by(e)),
            };
            check_sequence(&event, run_id, &mut sequence)?;
            if let Some(record) = event.record {
                if let Some(&i) = indices.get(&record.id) {
                    report.records[i] = record
                } else {
                    indices.insert(record.id.clone(), report.records.len());
                    report.records.push(record);
                }
            }
            if let Some(note) = event.diagnostic {
                report.diagnostic(note)
            }
        }
    }
    Ok(report)
}
fn check_sequence(
    event: &JournalEvent,
    run_id: &str,
    sequence: &mut HashMap<String, u64>,
) -> Result<()> {
    if event.schema_version != SCHEMA_VERSION
        || event.run_id != run_id
        || event.fragment_id.is_empty()
    {
        return Err(invalid("Journal schema or run ID mismatch"));
    }
    let previous = sequence.entry(event.fragment_id.clone()).or_default();
    if previous.checked_add(1) != Some(event.sequence) {
        return Err(invalid("Duplicate or missing journal sequence"));
    }
    *previous = event.sequence;
    Ok(())
}
/// Leaf-test verdicts and pipeline execution totals, counted independently.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    /// Number of test records.
    pub tests: usize,
    /// Tests the underlying runner marked as passed.
    pub passed: usize,
    /// Tests the underlying runner marked as failed.
    pub failed: usize,
    /// Tests the underlying runner skipped.
    pub skipped: usize,
    /// Tests without a conclusive native verdict.
    pub unknown: usize,
    /// Observed pipeline executions.
    pub executions: usize,
    /// Pipeline executions that failed, including errors handled by a passing test.
    pub execution_errors: usize,
}
impl std::fmt::Display for Summary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Colibri recorded {} tests ({} passed, {} failed, {} skipped, {} unknown) and {} pipeline executions ({} errors).",
            self.tests,
            self.passed,
            self.failed,
            self.skipped,
            self.unknown,
            self.executions,
            self.execution_errors
        )
    }
}
/// The runner owns leaf-test status. Callback failures remain separately visible.
pub fn summarize(report: &RecorderReport) -> Summary {
    let mut result = Summary::default();
    for row in &report.records {
        match row.kind {
            RecordKind::Test => {
                result.tests += 1;
                match row.runner_status {
                    Some(Status::Passed) => result.passed += 1,
                    Some(Status::Failed) => result.failed += 1,
                    Some(Status::Skipped) => result.skipped += 1,
                    _ => result.unknown += 1,
                }
            }
            RecordKind::Execution => {
                result.executions += 1;
                result.execution_errors += usize::from(row.status == Status::Failed);
            }
            _ => {}
        }
    }
    result
}
/// Population statistics over the finite samples of one metric.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Statistics {
    /// Number of finite observations.
    pub count: usize,
    /// Smallest observation.
    pub min: f64,
    /// Largest observation.
    pub max: f64,
    /// Arithmetic mean.
    pub mean: f64,
    /// Nearest-rank median.
    pub p50: f64,
    /// Nearest-rank 95th percentile.
    pub p95: f64,
    /// Population variance.
    pub variance: f64,
    /// Square root of the population variance.
    pub standard_deviation: f64,
}
/// Population variance by Welford's algorithm and nearest-rank percentiles.
pub fn statistics(values: &[f64]) -> Option<Statistics> {
    let mut sorted = values
        .iter()
        .copied()
        .filter(|x| x.is_finite())
        .collect::<Vec<_>>();
    let count = sorted.len();
    if count == 0 {
        return None;
    }
    sorted.sort_by(f64::total_cmp);
    let (mut mean, mut m2) = (0., 0.);
    for (i, &x) in sorted.iter().enumerate() {
        let delta = x - mean;
        mean += delta / (i + 1) as f64;
        m2 += delta * (x - mean);
    }
    let variance = m2 / count as f64;
    let rank = |pct: usize| sorted[(count * pct).div_ceil(100) - 1];
    Some(Statistics {
        count,
        min: sorted[0],
        max: sorted[count - 1],
        mean,
        p50: rank(50),
        p95: rank(95),
        variance,
        standard_deviation: variance.sqrt(),
    })
}
/// Per-target execution statistics grouped by operation and contract identity.
#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileGroup {
    /// Network label, when observed.
    pub network: Option<String>,
    /// Application client label.
    pub client: Option<String>,
    /// Target contract address, when applicable.
    pub contract: Option<String>,
    /// Contract function, when applicable.
    pub method: Option<String>,
    /// Pipeline category.
    pub kind: ExecutionKind,
    /// Number of executions in the group.
    pub executions: usize,
    /// Distribution of measured elapsed milliseconds.
    pub duration_ms: Option<Statistics>,
    /// Distribution of simulated CPU budgets.
    pub instructions: Option<Statistics>,
    /// Distribution of simulated disk read sizes.
    pub disk_read_bytes: Option<Statistics>,
    /// Distribution of simulated write sizes.
    pub write_bytes: Option<Statistics>,
}
/// Group only comparable executions. Missing samples are excluded, not treated as zeros.
pub fn profile_groups(report: &RecorderReport) -> Vec<ProfileGroup> {
    let mut groups = BTreeMap::new();
    for row in &report.records {
        if let Some(e) = row.execution.as_deref() {
            let key = (
                e.network.clone(),
                e.client.clone(),
                e.contract.clone(),
                e.method.clone(),
                e.kind,
            );
            groups
                .entry(key)
                .or_insert_with(Vec::new)
                .push((row.duration_ms, e.simulations.last()));
        }
    }
    groups
        .into_iter()
        .map(|((network, client, contract, method, kind), rows)| {
            let values = |metric: fn(&ResourceProfile) -> Option<u32>| {
                let items = rows
                    .iter()
                    .filter_map(|(_, profile)| profile.and_then(metric))
                    .map(f64::from)
                    .collect::<Vec<_>>();
                statistics(&items)
            };
            let durations = rows.iter().filter_map(|(ms, _)| *ms).collect::<Vec<_>>();
            ProfileGroup {
                network,
                client,
                contract,
                method,
                kind,
                executions: rows.len(),
                duration_ms: statistics(&durations),
                instructions: values(|v| v.instructions),
                disk_read_bytes: values(|v| v.disk_read_bytes),
                write_bytes: values(|v| v.write_bytes),
            }
        })
        .collect()
}
