//! Select the exact new or changed build artifact. Never choose an
//! arbitrary result when several matching files are present.
use super::*;
use async_trait::async_trait;
use std::{collections::BTreeMap, fs, io::Read, path::Path, sync::Arc};

/// Wasm digests by source-relative path before a build.
pub type BuildArtifactSnapshot = BTreeMap<String, String>;
/// A new or changed build product eligible for comparison with the target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildArtifactCandidate {
    /// Path relative to the build's source directory.
    pub path: String,
    /// Complete module used for byte comparison.
    pub bytes: Arc<[u8]>,
    /// Length of the module in bytes.
    pub size: usize,
    /// Hex SHA-256 of the module.
    pub sha256: String,
}
impl BuildArtifactCandidate {
    /// Measure the supplied bytes and calculate their digest.
    pub fn new(path: impl Into<String>, bytes: impl Into<Arc<[u8]>>) -> Self {
        let bytes = bytes.into();
        Self {
            path: path.into(),
            size: bytes.len(),
            sha256: sha256_hex(&bytes),
            bytes,
        }
    }
    /// Return a report entry that omits the module bytes.
    pub fn evidence(&self) -> BuildArtifactCandidateEvidence {
        VerificationArtifactEvidence {
            path: self.path.clone(),
            size: self.size,
            sha256: self.sha256.clone(),
        }
    }
}

/// Discover Wasm artifacts while excluding unchanged inputs.
#[async_trait]
pub trait BuildArtifactCollector: Send + Sync {
    /// Record the eligible pre-build artifacts for this workspace.
    async fn snapshot(
        &self,
        root: &Path,
        limits: &BuildVerificationLimits,
    ) -> Result<BuildArtifactSnapshot>;
    /// Return new and modified candidates within the configured limits.
    async fn collect(
        &self,
        root: &Path,
        before: &BuildArtifactSnapshot,
        limits: &BuildVerificationLimits,
    ) -> Result<Vec<BuildArtifactCandidate>>;
}
/// Walks the local source tree and orders changed Wasm modules by path.
#[derive(Default, Clone, Copy)]
pub struct DefaultBuildArtifactCollector;

fn unsafe_path(path: &str) -> ColibriError {
    BLDV_067.data(json!({"path":path}))
}
/// Check that a relative file name is safe to use as an artifact path.
pub fn assert_safe_artifact_relative_path(path: &str) -> Result<()> {
    if path.is_empty()
        || path.starts_with('/')
        || path.contains(['\0', '\\', ':'])
        || path.split('/').any(|s| matches!(s, ".." | "." | ""))
    {
        return Err(unsafe_path(path));
    }
    Ok(())
}
fn eligible(path: &str) -> bool {
    let mut parts = path.rsplit('/');
    let Some(stem) = parts.next().and_then(|s| s.strip_suffix(".wasm")) else {
        return false;
    };
    let profile = parts.next();
    let target = parts.next();
    !stem.is_empty()
        && profile != Some("deps")
        && matches!(target, Some("wasm32v1-none" | "wasm32-unknown-unknown"))
        && !path.contains("/deps/")
}
fn limit(path: &str, size: usize, maximum: usize) -> Result<()> {
    if size > maximum {
        return Err(BLDV_066.data(json!({"path":path,"actual":size,"maximum":maximum})));
    }
    Ok(())
}
/// Read a single candidate, checking the configured cap before allocation and
/// during the read. A symbolic link cannot substitute for a contract.
pub fn read_build_artifact_candidate(
    path: &Path,
    relative: &str,
    limits: &BuildVerificationLimits,
) -> Result<BuildArtifactCandidate> {
    assert_safe_artifact_relative_path(relative)?;
    let failed = |err: std::io::Error| BLDV_029.data(json!({"path":relative})).with_cause(err);
    let info = path.symlink_metadata().map_err(failed)?;
    if info.is_symlink() {
        return Err(unsafe_path(relative));
    }
    if !info.is_file() {
        return Err(BLDV_029.data(json!({"path":relative})));
    }
    let maximum = limits.max_artifact_bytes;
    limit(
        relative,
        usize::try_from(info.len()).unwrap_or(usize::MAX),
        maximum,
    )?;
    let mut bytes = vec![];
    let size = fs::File::open(path)
        .and_then(|file| {
            file.take((maximum as u64).saturating_add(1))
                .read_to_end(&mut bytes)
        })
        .map_err(failed)?;
    limit(relative, size, maximum).map(|()| BuildArtifactCandidate::new(relative, bytes))
}

fn walk(
    root: &Path,
    code: ErrorCode,
    limits: &BuildVerificationLimits,
    mut visit: impl FnMut(BuildArtifactCandidate) -> Result<()>,
) -> Result<()> {
    let mut pending = vec![root.to_owned()];
    let fail = |e| code.caused_by(e);
    while let Some(dir) = pending.pop() {
        fs::read_dir(dir).map_err(fail)?.try_for_each(|item| {
            item.and_then(|entry| entry.file_type().map(|ty| (entry.path(), ty)))
                .map_err(fail)
                .and_then(|(path, info)| {
                    let suffix = path.strip_prefix(root).expect("child path");
                    let relative = normalize_source_path(suffix, limits)
                        .map_err(|e| unsafe_path(&suffix.to_string_lossy()).with_cause(e))?;

                    if info.is_dir() {
                        pending.push(path);
                    } else if eligible(&relative) {
                        read_build_artifact_candidate(&path, &relative, limits)
                            .and_then(&mut visit)?;
                    }
                    Ok(())
                })
        })?;
    }
    Ok(())
}
#[async_trait]
impl BuildArtifactCollector for DefaultBuildArtifactCollector {
    async fn snapshot(
        &self,
        root: &Path,
        limits: &BuildVerificationLimits,
    ) -> Result<BuildArtifactSnapshot> {
        let (root, limits) = (root.to_owned(), *limits);
        blocking(BLDV_035, move || {
            let mut snapshot = BuildArtifactSnapshot::new();
            walk(&root, BLDV_035, &limits, |item| {
                snapshot.insert(item.path, item.sha256);
                Ok(())
            })
            .map(|()| snapshot)
        })
        .await
    }
    async fn collect(
        &self,
        root: &Path,
        before: &BuildArtifactSnapshot,
        limits: &BuildVerificationLimits,
    ) -> Result<Vec<BuildArtifactCandidate>> {
        let (root, before, limits) = (root.to_owned(), before.clone(), *limits);
        blocking(BLDV_087, move || {
            let mut candidates = vec![];
            let mut total = 0usize;
            walk(&root, BLDV_087, &limits, |item| {
                if before.get(&item.path) == Some(&item.sha256) {
                    return Ok(());
                }
                total = total.saturating_add(item.size);
                limit("<all-candidates>", total, limits.max_artifact_bytes)?;
                candidates.push(item);
                Ok(())
            })?;
            candidates.sort_by(|a, b| a.path.cmp(&b.path));
            Ok(candidates)
        })
        .await
    }
}

/// Require one candidate matching the recipe's profile and optional package.
pub fn select_build_artifact_candidate<'a>(
    candidates: &'a [BuildArtifactCandidate],
    recipe: &ContractBuildRecipe,
) -> Result<&'a BuildArtifactCandidate> {
    let value = |prefix: &str| recipe.options.iter().find_map(|s| s.strip_prefix(prefix));
    let package = value("--package=").map(|p| format!("{}.wasm", p.replace('-', "_")));
    let profile = value("--profile=").unwrap_or("release");
    let selected = candidates
        .iter()
        .filter(|c| {
            let mut parts = c.path.rsplit('/');
            let name = parts.next();
            parts.next() == Some(profile) && package.as_deref().is_none_or(|p| Some(p) == name)
        })
        .collect::<Vec<_>>();
    match selected.as_slice() {
        [] => Err(BLDV_027.failure()),
        [one] => Ok(one),
        many => {
            Err(BLDV_028.data(json!({"paths":many.iter().map(|c|&c.path).collect::<Vec<_>>()})))
        }
    }
}
