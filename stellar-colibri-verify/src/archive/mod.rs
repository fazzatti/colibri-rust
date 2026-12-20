//! Bounded extraction into a disposable workspace. Archive paths are
//! normalized before any write, and links and non-regular files are rejected.
use super::*;
use VerificationArchiveFormat as Format;
use async_trait::async_trait;
use std::{
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
    sync::Arc,
};
mod files;
mod paths;
mod tar;
mod zip;
pub use files::{materialize_archive_entries, normalize_source_path};
pub use paths::{normalize_archive_path, resolve_archive_destination};

/// Prefer an explicit format or infer it from the archive name without query or fragment.
pub fn detect_archive_format(name: &str, explicit: Option<Format>) -> Result<Format> {
    if let Some(fmt) = explicit {
        return Ok(fmt);
    }
    let file = name.split(['?', '#']).next().unwrap().to_ascii_lowercase();
    if file.ends_with(".tar.gz") || file.ends_with(".tgz") {
        Ok(Format::TarGzip)
    } else if file.ends_with(".zip") {
        Ok(Format::Zip)
    } else if file.ends_with(".tar") {
        Ok(Format::Tar)
    } else {
        Err(BLDV_012.error("Choose a .tar, .tar.gz, .tgz or .zip source archive"))
    }
}

/// Reject a measured value above its inclusive bound and report all three arguments.
pub fn assert_archive_limit(limit: &str, actual: usize, maximum: usize) -> Result<()> {
    if actual > maximum {
        Err(BLDV_014
            .error(format!("The {limit} limit is {maximum}"))
            .with_data(json!({"limit":limit,"actual":actual,"maximum":maximum})))
    } else {
        Ok(())
    }
}
fn bounded(read: &mut dyn Read, maximum: usize, code: ErrorCode) -> Result<Vec<u8>> {
    let mut bytes = vec![];
    read.take((maximum as u64).saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| code.caused_by(e))?;
    assert_archive_limit("decompressed archive byte", bytes.len(), maximum).map(|()| bytes)
}

/// Decoded regular file or directory, prior to destination validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationArchiveEntry {
    /// Relative member name subject to normalization before extraction.
    pub path: String,
    /// Uncompressed file contents.
    pub bytes: Vec<u8>,
    /// True for a directory entry.
    pub directory: bool,
}
/// Bytes or local directory supplied to an extractor.
#[derive(Clone)]
pub enum ResolvedSourceContent {
    /// Downloaded or caller-supplied archive.
    Archive {
        /// Original archive contents, still compressed where applicable.
        bytes: Arc<[u8]>,
        /// File name or locator used to infer the format.
        name: String,
        /// Parser selected for these bytes.
        format: Format,
    },
    /// Directory to copy into the disposable build workspace.
    Directory(PathBuf),
}
/// Source material paired with the evidence for its resolution.
#[derive(Clone)]
pub struct ResolvedVerificationSource {
    /// Source input to copy or unpack.
    pub content: ResolvedSourceContent,
    /// Origins, source digest and any policy decisions available before extraction.
    pub evidence: VerificationSourceEvidence,
}
impl std::fmt::Debug for ResolvedVerificationSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.evidence.fmt(f)
    }
}
impl ResolvedVerificationSource {
    /// Record an in-memory archive with its measured size, SHA-256 and selected format.
    pub fn archive(
        name: impl Into<String>,
        bytes: impl Into<Arc<[u8]>>,
        format: Option<Format>,
    ) -> Result<Self> {
        let name = name.into();
        let bytes = bytes.into();
        detect_archive_format(&name, format).map(|format| {
            let evidence = VerificationSourceEvidence {
                kind: SourceKind::Archive,
                content: SourceContent::Archive,
                requested_locator: None,
                resolved_locator: None,
                requested_revision: None,
                resolved_revision: None,
                format: Some(format),
                size: Some(bytes.len()),
                content_type: None,
                sha256: Some(sha256_hex(&bytes)),
                policy: None,
            };
            Self {
                content: ResolvedSourceContent::Archive {
                    bytes,
                    name,
                    format,
                },
                evidence,
            }
        })
    }
    /// Record a local source path without reading it.
    pub fn directory(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let evidence = VerificationSourceEvidence {
            kind: SourceKind::Path,
            content: SourceContent::Directory,
            requested_locator: Some(path.to_string_lossy().into_owned()),
            resolved_locator: None,
            requested_revision: None,
            resolved_revision: None,
            format: None,
            size: None,
            content_type: None,
            sha256: None,
            policy: None,
        };
        Self {
            content: ResolvedSourceContent::Directory(path),
            evidence,
        }
    }
}
/// Borrowed source, workspace and extraction budget for one build.
pub struct VerificationArchiveExtractorInput<'a> {
    /// Resolved material, including any remote origin information.
    pub source: &'a ResolvedVerificationSource,
    /// Disposable directory that will hold the extracted source tree.
    pub workspace_directory: &'a Path,
    /// Maximum sizes, entry count and path length allowed for this run.
    pub limits: &'a BuildVerificationLimits,
}
/// Build root and measured extraction totals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationArchiveExtractorOutput {
    /// Working directory for the build command.
    pub source_directory: PathBuf,
    /// Archive format used, absent when copying a directory.
    pub format: Option<Format>,
    /// Number of source entries handled by the extractor.
    pub files: usize,
    /// Total uncompressed file bytes.
    pub extracted_bytes: usize,
}
/// Provide a build tree from a resolved source under the supplied limits.
#[async_trait]
pub trait VerificationArchiveExtractor: Send + Sync {
    /// Copy or unpack into this run's workspace and return the measured root.
    async fn extract(
        &self,
        input: VerificationArchiveExtractorInput<'_>,
    ) -> Result<VerificationArchiveExtractorOutput>;
}
/// Copies local trees or extracts single-root tar, gzip tar and ZIP archives.
#[derive(Default, Clone, Copy)]
pub struct DefaultVerificationArchiveExtractor;
#[async_trait]
impl VerificationArchiveExtractor for DefaultVerificationArchiveExtractor {
    async fn extract(
        &self,
        input: VerificationArchiveExtractorInput<'_>,
    ) -> Result<VerificationArchiveExtractorOutput> {
        let root = input.workspace_directory.to_path_buf();
        let source = input.source.clone();
        let limits = *input.limits;
        blocking(BLDV_044, move || {
            Self::extract_into(&source, &root, &limits)
        })
        .await
    }
}
impl DefaultVerificationArchiveExtractor {
    /// Synchronous interface for offline callers.
    pub fn extract_into(
        source: &ResolvedVerificationSource,
        workspace: &Path,
        limits: &BuildVerificationLimits,
    ) -> Result<VerificationArchiveExtractorOutput> {
        let root = workspace.join("source");
        match &source.content {
            ResolvedSourceContent::Directory(path) => files::copy_directory(path, &root, limits),
            ResolvedSourceContent::Archive { bytes, format, .. } => {
                let mut entries = decode_archive(bytes, *format, limits)?;
                let (top, total) = paths::validate(&mut entries, limits)?;
                materialize_archive_entries(&root, &entries).map(|()| {
                    VerificationArchiveExtractorOutput {
                        source_directory: root.join(top),
                        format: Some(*format),
                        files: entries.len(),
                        extracted_bytes: total,
                    }
                })
            }
        }
    }
}
/// Decode only regular files and directory records. Extraction additionally
/// validates the single-root topology and all destinations.
pub fn decode_archive(
    bytes: &[u8],
    format: Format,
    limits: &BuildVerificationLimits,
) -> Result<Vec<VerificationArchiveEntry>> {
    assert_archive_limit("archive byte", bytes.len(), limits.max_archive_bytes)?;
    match format {
        Format::Tar => tar::parse(bytes, limits),
        Format::TarGzip => {
            let max = limits
                .max_extracted_bytes
                .saturating_add(limits.max_files.saturating_mul(512))
                .saturating_add(1024);
            bounded(&mut flate2::read::MultiGzDecoder::new(bytes), max, BLDV_043)
                .and_then(|raw| tar::parse(&raw, limits))
                .map_err(|err| {
                    if err.is(BLDV_014) {
                        BLDV_043.caused_by(err)
                    } else {
                        err
                    }
                })
        }
        Format::Zip => zip::parse(bytes, limits).map_err(|err| {
            if err.is(BLDV_014) {
                BLDV_061.caused_by(err)
            } else {
                err
            }
        }),
    }
}
