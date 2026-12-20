use super::*;
use std::{fs, io::Read, path::PathBuf};
/// Read an archive supplied in memory.
#[derive(Default, Clone, Copy)]
pub struct ArchiveVerificationSourceProvider;
fn local(
    name: &str,
    bytes: impl Into<Arc<[u8]>>,
    format: Option<VerificationArchiveFormat>,
    kind: SourceKind,
) -> Result<ResolvedVerificationSource> {
    ResolvedVerificationSource::archive(name, bytes, format).map(|mut source| {
        source.evidence.kind = kind;
        source.evidence.resolved_locator = Some(name.into());
        source.evidence.requested_locator = Some(name.into());
        source
    })
}
#[async_trait]
impl VerificationSourceProvider for ArchiveVerificationSourceProvider {
    async fn resolve(
        &self,
        input: VerificationSourceProviderInput<'_>,
    ) -> Result<ResolvedVerificationSource> {
        let VerificationSource::Archive {
            bytes,
            name,
            format,
        } = input.source
        else {
            return Err(BLDV_100.failure());
        };
        assert_archive_limit("archive byte", bytes.len(), input.limits.max_archive_bytes)?;
        local(name, bytes.as_slice(), *format, SourceKind::Archive)
    }
}
/// Load a local archive or resolve a source directory.
#[derive(Default, Clone, Copy)]
pub struct FileVerificationSourceProvider;
fn read_source(path: PathBuf, strict: bool, maximum: usize) -> Result<ResolvedVerificationSource> {
    let (path, meta) = std::path::absolute(&path)
        .and_then(|p| p.symlink_metadata().map(|info| (p, info)))
        .map_err(|e| BLDV_011.data(json!({"path":path})).with_cause(e))?;
    if meta.is_symlink() {
        return Err(BLDV_013.error("Source root cannot be a symbolic link"));
    }
    if meta.is_dir() {
        if strict {
            return Err(BLDV_011.error("Strict SEP-58 requires exact source archive bytes"));
        }
        return Ok(ResolvedVerificationSource::directory(path));
    }
    if !meta.is_file() {
        return Err(BLDV_011.error("Expected a local directory or regular archive file"));
    }
    assert_archive_limit(
        "archive byte",
        usize::try_from(meta.len()).unwrap_or(usize::MAX),
        maximum,
    )?;
    let mut bytes = Vec::new();
    fs::File::open(&path)
        .and_then(|f| {
            f.take((maximum as u64).saturating_add(1))
                .read_to_end(&mut bytes)
        })
        .map_err(|e| BLDV_047.data(json!({"path":path})).with_cause(e))?;
    assert_archive_limit("archive byte", bytes.len(), maximum)
        .and_then(|()| local(&path.to_string_lossy(), bytes, None, SourceKind::Path))
}
#[async_trait]
impl VerificationSourceProvider for FileVerificationSourceProvider {
    async fn resolve(
        &self,
        input: VerificationSourceProviderInput<'_>,
    ) -> Result<ResolvedVerificationSource> {
        let VerificationSource::Path { path } = input.source else {
            return Err(BLDV_101.failure());
        };
        let (path, strict, maximum) = (path.clone(), input.strict, input.limits.max_archive_bytes);
        blocking(BLDV_047, move || read_source(path, strict, maximum)).await
    }
}
