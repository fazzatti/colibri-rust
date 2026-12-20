use super::*;
use std::{
    collections::{HashMap, HashSet},
    path::{Component, Path, PathBuf},
};
use url::Url;

/// Origin of native test verdicts used during aggregation.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RunnerKind {
    /// Rust test harness output.
    #[default]
    Rust,
    /// Deno test run with JUnit results.
    Deno,
    /// Node test runner evidence.
    Node,
}

/// Run identity and lifecycle shared by the parent process and its journals.
#[skip_serializing_none]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RunManifest {
    /// Report format version.
    pub schema_version: u8,
    /// Unique identity used to reject unrelated fragments.
    pub run_id: String,
    /// Original runner working directory for resolving test paths.
    pub cwd: String,
    /// Start timestamp in RFC 3339.
    pub started_at: String,
    /// Completion timestamp when the runner finished.
    pub ended_at: Option<String>,
    /// Native command status when available.
    pub exit_code: Option<i32>,
    /// Whether HTML output was requested.
    pub html: Option<bool>,
    /// Old Deno runs omit this field.
    pub runtime: Option<RunnerKind>,
}
impl RunManifest {
    /// Create a Rust run with a fresh ID and start time.
    pub fn new(cwd: &Path, html: bool) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            run_id: id(),
            cwd: cwd.to_string_lossy().into_owned(),
            started_at: now(),
            ended_at: None,
            exit_code: None,
            html: Some(html),
            runtime: Some(RunnerKind::Rust),
        }
    }
    pub(super) fn kind(&self) -> RunnerKind {
        self.runtime.unwrap_or(RunnerKind::Deno)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Verdict {
    Passed,
    Failed,
    Skipped,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
struct ResultRow {
    #[serde(skip_serializing_if = "Option::is_none")]
    file: Option<String>,
    path: Vec<String>,
    status: Verdict,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
}
impl ResultRow {
    fn apply(&self, record: &mut EvidenceRecord) {
        record.runner_status = Some(match self.status {
            Verdict::Passed => Status::Passed,
            Verdict::Skipped => Status::Skipped,
            Verdict::Failed => Status::Failed,
        });
        if let Some(text) = &self.detail {
            record.data = Some(json!({"callback":record.data,"runnerFailure":text}));
        }
    }
}
type Key = (PathBuf, Vec<String>);
type Results = BTreeMap<Key, Vec<ResultRow>>;

fn resolve(cwd: &Path, file: &str) -> Result<PathBuf> {
    if file.starts_with("file:") {
        return Url::parse(file)
            .ok()
            .and_then(|u| u.to_file_path().ok())
            .ok_or_else(|| invalid("Invalid runner file URL"));
    }
    let mut path = PathBuf::new();
    for part in cwd.join(file).components() {
        match part {
            Component::ParentDir => {
                path.pop();
            }
            Component::CurDir => {}
            _ => path.push(part),
        }
    }
    Ok(path)
}
fn registration(record: &EvidenceRecord, kind: RunnerKind, cwd: &Path) -> Result<Option<Key>> {
    let check_suite = kind != RunnerKind::Rust && record.kind == RecordKind::Suite;
    if record.kind != RecordKind::Test && !check_suite {
        return Ok(None);
    }
    let path = record
        .path
        .as_deref()
        .unwrap_or_else(|| std::slice::from_ref(&record.name));
    if kind == RunnerKind::Rust {
        return Ok(Some((PathBuf::new(), vec![path.join("::")])));
    }
    let path = if kind == RunnerKind::Deno {
        vec![path.join(" > ")]
    } else {
        path.to_vec()
    };
    resolve(cwd, &record.file).map(|file| Some((file, path)))
}
#[derive(Default)]
struct Index {
    counts: HashMap<Key, usize>,
    names: HashMap<Vec<String>, usize>,
    aliases: HashMap<Vec<String>, Vec<Key>>,
}
impl Index {
    fn new(keys: &[Option<Key>], results: &Results, kind: RunnerKind) -> Self {
        let mut index = Self::default();
        for key in keys.iter().flatten() {
            *index.counts.entry(key.clone()).or_default() += 1;
            *index.names.entry(key.1.clone()).or_default() += 1;
        }
        for key in results.keys() {
            let name = key.1.clone();
            if kind == RunnerKind::Rust {
                // Match an unqualified test name only when both sides are unique.
                if let Some((_, leaf)) = name[0].rsplit_once("::") {
                    index
                        .aliases
                        .entry(vec![leaf.to_string()])
                        .or_default()
                        .push(key.clone());
                }
            }
            index.aliases.entry(name).or_default().push(key.clone());
        }
        index
    }
    fn find(&self, key: &Key, results: &Results, kind: RunnerKind) -> Option<Key> {
        if self.counts[key] != 1 {
            return None;
        }
        if results.contains_key(key) {
            return Some(key.clone());
        }
        if kind == RunnerKind::Node || self.names[&key.1] != 1 {
            return None;
        }
        let candidates = match self.aliases.get(&key.1) {
            Some(entries) => entries,
            None if kind == RunnerKind::Deno => {
                let name = vec![format!("global > {}", key.1[0])];
                self.aliases.get(&name)?
            }
            _ => return None,
        };
        let [single] = candidates.as_slice() else {
            return None;
        };
        (!self.counts.contains_key(single)).then(|| single.clone())
    }
}
// Libtest also reports cases without an SDK observer. Keep these verdicts
// separate from callback status, which was never observed for those tests.
fn native_cases(report: &mut RecorderReport, rows: &[ResultRow]) {
    for row in rows {
        let mut record = EvidenceRecord::new(
            RecordKind::Test,
            row.path.join("::"),
            Attribution {
                file: "libtest".into(),
                ..Default::default()
            },
        );
        record.status = Status::Unknown;
        record.path = Some(row.path.clone());
        row.apply(&mut record);
        report.records.push(record);
    }
}

fn unmatched(
    report: &mut RecorderReport,
    kind: RunnerKind,
    index: &Index,
    key: &Key,
    rows: &[ResultRow],
) {
    if kind == RunnerKind::Rust && !index.counts.contains_key(key) {
        native_cases(report, rows);
    }
    if rows.iter().any(|r| r.status == Verdict::Failed) {
        report.diagnostic(format!(
            "Runner failure outside a uniquely recorded test in {} {}",
            key.0.display(),
            key.1.join(" > ")
        ));
    }
}

fn reconcile(
    report: &mut RecorderReport,
    results: Results,
    cwd: &Path,
    kind: RunnerKind,
) -> Result<()> {
    let keys = report
        .records
        .iter()
        .map(|r| registration(r, kind, cwd))
        .collect::<Result<Vec<_>>>()?;
    let index = Index::new(&keys, &results, kind);
    let mut used = HashSet::new();
    for (i, key) in keys.into_iter().enumerate() {
        let Some(key) = key else { continue };
        let record = &mut report.records[i];
        let matched = index.find(&key, &results, kind).and_then(|k| {
            let [one] = results[&k].as_slice() else {
                return None;
            };
            used.insert(k);
            Some(one)
        });
        if let Some(one) = matched {
            one.apply(record);
        } else {
            record.runner_status = Some(Status::Unknown);
            let msg = format!(
                "No unique runner result for {} and {}. The test may be filtered, interrupted or ambiguous.",
                record.file,
                key.1.join(" > ")
            );
            report.diagnostic(msg);
        }
    }
    for (key, rows) in results {
        if !used.contains(&key) {
            unmatched(report, kind, &index, &key, &rows);
        }
    }
    Ok(())
}

#[derive(Deserialize, Serialize, Default)]
struct Chunk {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    results: Option<Vec<ResultRow>>,
    #[serde(default)]
    complete: bool,
}
fn parse_chunks(text: &str, cwd: &Path, kind: RunnerKind) -> Result<(Results, bool)> {
    let mut results = Results::new();
    let mut complete = false;
    for line in text.trim().split('\n') {
        let chunk: Chunk = serde_json::from_str(line).map_err(|e| TTO_REC_002.caused_by(e))?;
        if chunk.complete {
            complete = true;
            continue;
        }
        for row in chunk
            .results
            .ok_or_else(|| invalid("Missing runner results"))?
        {
            if row.path.is_empty() {
                return Err(invalid("Missing runner test path"));
            }
            let file = if kind == RunnerKind::Node {
                let path = chunk
                    .file
                    .as_ref()
                    .or(row.file.as_ref())
                    .ok_or_else(|| invalid("Missing Node worker file"))?;
                resolve(cwd, path)?
            } else {
                PathBuf::new()
            };
            results
                .entry((file, row.path.clone()))
                .or_default()
                .push(row);
        }
    }
    Ok((results, complete))
}
fn reconcile_chunks(
    report: &mut RecorderReport,
    text: &str,
    cwd: &Path,
    kind: RunnerKind,
) -> Result<()> {
    let (mut results, complete) = parse_chunks(text, cwd, kind)?;
    if kind == RunnerKind::Rust {
        // In a combined run the workspace phase skips service tests before
        // the integration phase actually runs them. Keep all real attempts.
        for rows in results.values_mut() {
            if rows.iter().any(|r| r.status != Verdict::Skipped) {
                rows.retain(|r| r.status != Verdict::Skipped);
            }
        }
    }
    if !complete {
        report.diagnostic(format!("{kind:?} runner results are incomplete."));
    }
    reconcile(report, results, cwd, kind)
}
/// Merge Node test verdicts into recorder evidence while retaining callback outcomes.
pub fn reconcile_node_results(report: &mut RecorderReport, text: &str, cwd: &Path) -> Result<()> {
    reconcile_chunks(report, text, cwd, RunnerKind::Node)
}
/// Reconcile native Rust test verdicts with recorded leaf tests.
///
/// Unobserved tests appear under `libtest` with their native verdict and an
/// unknown callback status. Executed cases supersede skips of the same path.
/// Conflicting executions never overwrite a recorded callback's outcome.
pub fn reconcile_rust_results(report: &mut RecorderReport, text: &str) -> Result<()> {
    reconcile_chunks(report, text, Path::new(""), RunnerKind::Rust)
}

fn parse_case(node: roxmltree::Node<'_, '_>) -> Result<ResultRow> {
    let required = |key: &str| {
        node.attribute(key)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| invalid("JUnit testcase requires a name and classname"))
    };
    let name = required("name")?;
    let file = required("classname")?;
    let failure = node
        .children()
        .find(|n| n.has_tag_name("failure") || n.has_tag_name("error"));
    let status = if failure.is_some() {
        Verdict::Failed
    } else if node.children().any(|n| n.has_tag_name("skipped")) {
        Verdict::Skipped
    } else {
        Verdict::Passed
    };
    let detail = failure.map(|n| {
        n.descendants()
            .filter(roxmltree::Node::is_text)
            .filter_map(|n| n.text())
            .collect::<String>()
            .trim()
            .to_owned()
    });
    Ok(ResultRow {
        file: Some(file.into()),
        path: vec![name.into()],
        status,
        detail,
    })
}
/// Import a Deno JUnit run without resolving any document type or external entity.
pub fn reconcile_junit(report: &mut RecorderReport, xml: &str, cwd: &Path) -> Result<()> {
    let doc = roxmltree::Document::parse_with_options(
        xml,
        roxmltree::ParsingOptions {
            allow_dtd: false,
            nodes_limit: 1_000_000,
            ..Default::default()
        },
    )
    .map_err(|e| TTO_REC_002.caused_by(e))?;
    if !doc.root_element().has_tag_name("testsuites") {
        return Err(invalid("Invalid JUnit root"));
    }
    let mut results = Results::new();
    for node in doc.descendants().filter(|n| n.has_tag_name("testcase")) {
        let row = parse_case(node)?;
        let file = resolve(cwd, row.file.as_deref().expect("required classname"))?;
        results
            .entry((file, row.path.clone()))
            .or_default()
            .push(row);
    }
    reconcile(report, results, cwd, RunnerKind::Deno)
}

/// Interpret stable libtest's default output. Preserve all user-facing output,
/// store only test names and verdicts, and never infer success from an exit code.
pub(super) fn rust_result(line: &str) -> Option<String> {
    let line = line.trim().strip_prefix("test ")?;
    let (name, tail) = line.rsplit_once(" ... ")?;
    let name = name.strip_suffix(" - should panic").unwrap_or(name);
    let verdict = match tail.split([',', ' ']).next().unwrap_or_default() {
        "ok" => Verdict::Passed,
        "FAILED" => Verdict::Failed,
        "ignored" => Verdict::Skipped,
        _ => return None,
    };
    let row = ResultRow {
        file: None,
        path: vec![name.into()],
        status: verdict,
        detail: None,
    };
    serde_json::to_string(&Chunk {
        results: Some(vec![row]),
        ..Default::default()
    })
    .ok()
}
