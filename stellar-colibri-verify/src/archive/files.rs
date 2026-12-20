use super::*;
use paths::unsafe_path;
use std::io::Write;
fn materialization(error: io::Error) -> ColibriError {
    BLDV_045.caused_by(error)
}
fn regular_directory(path: &Path) -> io::Result<()> {
    let info = fs::create_dir_all(path).and_then(|()| path.symlink_metadata())?;
    if !info.is_dir() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    Ok(())
}
fn subdirectory(root: &Path, path: &Path) -> io::Result<()> {
    let mut parent = root.to_owned();
    for component in path.components() {
        parent.push(component);
        regular_directory(&parent)?;
    }
    Ok(())
}
fn write_file(path: &Path, data: &[u8]) -> io::Result<()> {
    fs::File::create_new(path).and_then(|mut file| file.write_all(data))
}
/// Materialize prevalidated entries without overwriting existing files or
/// following symbolic links under the workspace's source directory.
pub fn materialize_archive_entries(
    root: &Path,
    entries: &[VerificationArchiveEntry],
) -> Result<()> {
    regular_directory(root).map_err(materialization)?;
    for entry in entries {
        let full = resolve_archive_destination(root, &entry.path)?;
        let path = Path::new(&entry.path);
        let dir = if entry.directory {
            path
        } else {
            path.parent().unwrap()
        };
        subdirectory(root, dir).map_err(materialization)?;
        if !entry.directory {
            write_file(&full, &entry.bytes).map_err(materialization)?;
        }
    }
    Ok(())
}
fn copying(e: io::Error) -> ColibriError {
    BLDV_065.caused_by(e)
}
fn read_file(path: &Path, len: u64, limit: usize) -> Result<Vec<u8>> {
    assert_archive_limit(
        "individual file byte",
        usize::try_from(len).unwrap_or(usize::MAX),
        limit,
    )?;
    fs::File::open(path)
        .map_err(copying)
        .and_then(|mut file| bounded(&mut file, limit, BLDV_065))
}
struct Directory<'a> {
    root: &'a Path,
    limits: &'a BuildVerificationLimits,
    waiting: Vec<PathBuf>,
    entries: Vec<VerificationArchiveEntry>,
    total: usize,
}
impl Directory<'_> {
    fn record(&mut self, source: PathBuf, info: fs::Metadata) -> Result<()> {
        assert_archive_limit("file count", self.entries.len() + 1, self.limits.max_files)?;
        let suffix = source.strip_prefix(self.root).expect("read_dir on a child");
        let path = normalize_source_path(suffix, self.limits)?;
        let bytes = if info.is_dir() {
            self.waiting.push(source);
            Vec::new()
        } else if info.is_file() {
            let remaining = self.limits.max_extracted_bytes - self.total;
            let data = read_file(
                &source,
                info.len(),
                remaining.min(self.limits.max_file_bytes),
            )?;
            self.total += data.len();
            data
        } else {
            return Err(unsafe_path(&path));
        };
        self.entries.push(VerificationArchiveEntry {
            directory: info.is_dir(),
            path,
            bytes,
        });
        Ok(())
    }
    fn collect(&mut self) -> Result<()> {
        while let Some(dir) = self.waiting.pop() {
            fs::read_dir(&dir)
                .map_err(copying)
                .and_then(|mut entries| {
                    entries.try_for_each(|item| {
                        item.and_then(|entry| entry.metadata().map(|info| (entry.path(), info)))
                            .map_err(copying)
                            .and_then(|(path, info)| self.record(path, info))
                    })
                })?;
        }
        Ok(())
    }
}
/// Convert a local OS path to an archive-relative UTF-8 path.
pub fn normalize_source_path(path: &Path, limits: &BuildVerificationLimits) -> Result<String> {
    let s = path.to_str().ok_or_else(|| unsafe_path("<non-UTF8>"))?;
    #[cfg(windows)]
    let s = &s.replace('\\', "/");
    normalize_archive_path(s, limits)
}
pub(super) fn copy_directory(
    root: &Path,
    to: &Path,
    limits: &BuildVerificationLimits,
) -> Result<VerificationArchiveExtractorOutput> {
    let info = fs::symlink_metadata(root).map_err(copying)?;
    if !info.is_dir() {
        return Err(unsafe_path(&root.to_string_lossy()));
    }
    let mut source = Directory {
        root,
        limits,
        entries: vec![],
        waiting: vec![root.to_owned()],
        total: 0,
    };
    source
        .collect()
        .and_then(|()| materialize_archive_entries(to, &source.entries))
        .map_err(|e| {
            if e.is(BLDV_013) {
                e
            } else {
                BLDV_065.caused_by(e)
            }
        })?;
    Ok(VerificationArchiveExtractorOutput {
        source_directory: to.into(),
        format: None,
        files: source.entries.len(),
        extracted_bytes: source.total,
    })
}
