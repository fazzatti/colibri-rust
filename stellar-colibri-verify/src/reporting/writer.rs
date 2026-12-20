use super::*;
use std::{
    io::{self, Write},
    path::PathBuf,
};
use tempfile::NamedTempFile;
/// On-disk representation for progress events.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VerificationLogFormat {
    /// One JSON object per line.
    #[default]
    Jsonl,
    /// Readable timestamps, levels, stage names and messages.
    Text,
}
/// Value that can supply a JSON verification record.
pub trait VerificationEvidenceDocument: Sync {
    /// Return the complete document to serialize.
    fn document(&self) -> Value;
}
impl VerificationEvidenceDocument for ContractBuildVerificationEvidence {
    fn document(&self) -> Value {
        json!(self)
    }
}
impl VerificationEvidenceDocument for ContractBuildVerificationResult {
    fn document(&self) -> Value {
        self.evidence().document()
    }
}
impl VerificationEvidenceDocument for BuildVerificationFailureReport {
    fn document(&self) -> Value {
        json!(self)
    }
}
fn write_file(path: &Path, data: &[u8]) -> io::Result<()> {
    let target = std::path::absolute(path)?;
    let mut temp = NamedTempFile::new_in(target.parent().unwrap_or(&target))?;
    temp.write_all(data)
        .and_then(|()| temp.as_file().sync_all())
        .and_then(|()| temp.persist(target).map(drop).map_err(Into::into))
}
async fn write(path: PathBuf, data: Vec<u8>, code: ErrorCode) -> Result<()> {
    blocking(code, move || {
        write_file(&path, &data).map_err(|e| code.data(json!({"path":path})).with_cause(e))
    })
    .await
}
/// Write a pretty-printed UTF-8 JSON document with a final newline.
pub async fn write_verification_evidence(
    path: &Path,
    value: &dyn VerificationEvidenceDocument,
) -> Result<()> {
    let mut data = serde_json::to_vec_pretty(&value.document()).expect("evidence is JSON");
    data.push(b'\n');
    write(path.to_owned(), data, BLDV_030).await
}
/// Render a single progress line with optional structured details.
pub fn render_text_event(event: &VerificationLogEvent) -> String {
    let label = json!(event.level).as_str().unwrap().to_ascii_uppercase();
    let stage = json!(event.stage);
    let mut line = format!(
        "{} {} {} {} {}",
        event.timestamp,
        label,
        stage.as_str().unwrap(),
        event.code,
        event.message
    );
    if let Some(data) = &event.data {
        line.push(' ');
        line.push_str(&data.to_string());
    }
    line
}
/// Persist events in the requested format in the supplied order.
pub async fn write_verification_logs(
    path: &Path,
    events: &[VerificationLogEvent],
    format: VerificationLogFormat,
) -> Result<()> {
    let mut data = vec![];
    for event in events {
        match format {
            VerificationLogFormat::Text => {
                data.extend_from_slice(render_text_event(event).as_bytes())
            }
            VerificationLogFormat::Jsonl => {
                serde_json::to_writer(&mut data, event).expect("structured log")
            }
        }
        data.push(b'\n');
    }
    write(path.to_owned(), data, BLDV_073).await
}
