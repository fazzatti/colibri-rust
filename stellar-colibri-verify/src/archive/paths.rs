use super::*;
use std::collections::{BTreeMap, BTreeSet};
pub(super) fn unsafe_path(path: &str) -> ColibriError {
    BLDV_013
        .error("Expected a portable path within the source root")
        .with_data(json!({"path":path}))
}

fn clean(path: &str) -> Result<String> {
    if path.starts_with('/') || path.contains(['\0', '\\', ':']) {
        return Err(unsafe_path(path));
    }
    let mut parts = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => continue,
            ".." => return Err(unsafe_path(path)),
            name => parts.push(name),
        }
    }
    if parts.is_empty() {
        return Err(unsafe_path(path));
    }
    Ok(parts.join("/"))
}
/// Enforce the UTF-16 path budget, remove redundant separators and reject traversal.
pub fn normalize_archive_path(path: &str, limits: &BuildVerificationLimits) -> Result<String> {
    if path.encode_utf16().count() > limits.max_path_length {
        return Err(unsafe_path(path));
    }
    clean(path)
}
/// Join a checked relative member name to the absolute workspace path without doing I/O.
pub fn resolve_archive_destination(root: &Path, relative_path: &str) -> Result<PathBuf> {
    let path = clean(relative_path)?;
    std::path::absolute(root)
        .map(|p| p.join(path))
        .map_err(|e| BLDV_045.caused_by(e))
}

#[derive(Default)]
struct Paths {
    roots: BTreeSet<String>,
    seen: BTreeMap<String, bool>,
}
impl Paths {
    fn add(&mut self, path: &str, directory: bool) -> Result<()> {
        if let Some(previous) = self.seen.insert(path.into(), directory) {
            let code = if previous == directory {
                BLDV_062
            } else {
                BLDV_063
            };
            return Err(code.data(json!({"path":path})));
        }
        let path_buf = Path::new(path);
        let prefix = format!("{path}/");
        if !directory
            && self
                .seen
                .range(prefix.clone()..)
                .next()
                .is_some_and(|(s, _)| s.starts_with(&prefix))
        {
            return Err(BLDV_063.data(json!({"path":path})));
        }
        for parent in path_buf.ancestors().skip(1) {
            let name = parent.to_str().expect("part of a UTF-8 path");
            if self.seen.get(name) == Some(&false) {
                return Err(BLDV_063.data(json!({"path":name})));
            }
        }
        let first = path.split('/').next().expect("nonempty normalized path");
        self.roots.insert(first.into());
        Ok(())
    }
    fn root(self) -> Result<String> {
        if self.roots.len() != 1 {
            return Err(BLDV_015.data(json!({"roots":self.roots})));
        }
        let name = self.roots.into_iter().next().unwrap();
        if self.seen.get(&name) == Some(&false) {
            return Err(BLDV_015.data(json!({"roots":[name]})));
        }
        Ok(name)
    }
}
pub(super) fn validate(
    entries: &mut [VerificationArchiveEntry],
    limits: &BuildVerificationLimits,
) -> Result<(String, usize)> {
    let mut paths = Paths::default();
    let mut size = 0usize;
    for entry in entries {
        entry.path = normalize_archive_path(&entry.path, limits)?;
        paths.add(&entry.path, entry.directory)?;
        size = size.saturating_add(entry.bytes.len());
    }
    paths.root().map(|root| (root, size))
}
