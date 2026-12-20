use super::*;
use std::{fs, io::Write, path::Path};

pub(super) fn io_error(e: std::io::Error) -> ColibriError {
    TTO_REC_002.caused_by(e)
}
pub(super) fn write(path: &Path, file: &str, body: &str) -> Result<()> {
    // Build a whole file next to its destination. A broken report never
    // truncates the last good copy and a destination symlink is not followed.
    tempfile::NamedTempFile::new_in(path)
        .and_then(|mut out| {
            out.write_all(body.as_bytes())
                .and_then(|()| out.persist(path.join(file)).map_err(|e| e.error))
        })
        .map(|_| ())
        .map_err(io_error)
}
pub(super) fn write_manifest(dir: &Path, manifest: &RunManifest) -> Result<()> {
    let text = serde_json::to_string_pretty(manifest).expect("run manifest");
    write(dir, "manifest.json", &text)
}
fn manifest(dir: &Path) -> Result<RunManifest> {
    let text = fs::read_to_string(dir.join("manifest.json")).map_err(io_error)?;
    let value: RunManifest = serde_json::from_str(&text).map_err(|e| TTO_REC_002.caused_by(e))?;
    if value.schema_version != SCHEMA_VERSION || value.run_id.trim().is_empty() {
        return Err(invalid("Invalid recorder run manifest"));
    }
    Ok(value)
}
fn fragments(dir: &Path) -> Result<Vec<String>> {
    let files = match fs::read_dir(dir.join("fragments")) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(io_error(e)),
    };
    let paths = files
        .map(|entry| {
            entry.and_then(|entry| {
                let path = entry.path();
                entry.file_type().map(|kind| {
                    (kind.is_file() && path.extension().is_some_and(|s| s == "jsonl"))
                        .then_some(path)
                })
            })
        })
        .collect::<std::io::Result<Vec<_>>>();
    paths
        .and_then(|items| {
            let mut paths: Vec<_> = items.into_iter().flatten().collect();
            paths.sort();
            paths.into_iter().map(fs::read_to_string).collect()
        })
        .map_err(io_error)
}
fn reconcile(dir: &Path, config: &RunManifest, report: &mut RecorderReport) -> Result<()> {
    let file = match config.kind() {
        RunnerKind::Node => "runner.node.jsonl",
        RunnerKind::Deno => "runner.junit.xml",
        RunnerKind::Rust => "runner.rust.jsonl",
    };
    let text = fs::read_to_string(dir.join(file)).map_err(io_error)?;
    let cwd = Path::new(&config.cwd);
    match config.kind() {
        RunnerKind::Node => reconcile_node_results(report, &text, cwd),
        RunnerKind::Deno => reconcile_junit(report, &text, cwd),
        RunnerKind::Rust => reconcile_rust_results(report, &text),
    }
}
/// Rebuild JSON and optionally HTML from a native Rust or TypeScript recorder
/// run. Ambiguous runner results never overwrite the observed callback status.
pub fn aggregate(dir: &Path, html: Option<bool>) -> Result<RecorderReport> {
    let config = manifest(dir)?;
    let journals = fragments(dir)?;
    let mut report = merge_fragments(&config.run_id, &journals)?;
    report.exit_code = config.exit_code;
    if let Err(err) = reconcile(dir, &config, &mut report) {
        report.diagnostic(format!("Runner reconciliation unavailable. {err}"));
    }
    if journals.is_empty() && report.records.is_empty() {
        report.diagnostic("No recorder fragments were produced. Check recorder initialization and directory permissions.");
    }
    if report.records.iter().any(|r| r.status == Status::Running) {
        report.diagnostic("Some observations did not finish before the runner exited.");
    }
    report.complete = config.ended_at.is_some() && report.diagnostics.is_empty();
    let text = serde_json::to_string_pretty(&report).expect("owned report");
    write(dir, "report.json", &format!("{text}\n"))?;
    if html.or(config.html) == Some(true) {
        write(dir, "report.html", &render_report(&report))?;
    }
    Ok(report)
}
/// A self-contained report. Embedded data is only read as JSON. All dynamic UI
/// text is rendered via DOM text nodes, including test names and stack traces.
pub fn render_report(report: &RecorderReport) -> String {
    let data =
        json!({"report":report,"summary":summarize(report),"profiles":profile_groups(report)});
    let payload = data
        .to_string()
        .replace('&', "\\u0026")
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029");
    let app = include_str!("report.js");
    let digest = base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        stellar_colibri::hash(app),
    );
    include_str!("report.html")
        .replace("{{APP}}", app)
        .replace("{{HASH}}", &digest)
        .replacen("{{PAYLOAD}}", &payload, 1)
}
