use super::*;
use std::{
    fs,
    io::{self, Write},
    path::Component,
};

/// Destination and overwrite policy for an inspected binding plan.
#[derive(Debug, Clone)]
pub struct WriteBindingsOptions {
    /// Directory under which every planned relative path is written.
    pub directory: PathBuf,
    /// Permit replacement of marked generated files. Editable scaffold files survive.
    pub force: bool,
}
impl WriteBindingsOptions {
    /// Choose a destination with replacement disabled.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            directory: path.into(),
            force: false,
        }
    }
}
/// File-level outcome of writing a binding plan.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WriteBindingsResult {
    /// Relative paths created or regenerated.
    pub written: Vec<String>,
    /// Existing scaffold paths deliberately left unchanged.
    pub preserved: Vec<String>,
}

pub(super) fn io_error(error: io::Error) -> ColibriError {
    CBG_004.error(error.to_string()).with_cause(error)
}
/// Check links themselves, including broken links. Retain access and traversal errors.
fn inspect(path: &Path) -> Result<Option<fs::Metadata>> {
    match path.symlink_metadata() {
        Ok(info) if info.is_symlink() => {
            Err(CBG_004.error(format!("Refusing symbolic link {}", path.display())))
        }
        Ok(info) => Ok(Some(info)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io_error(e)),
    }
}
/// Reject an empty destination, a final symlink or an existing non-directory.
pub fn check_directory(path: &Path) -> Result<()> {
    if path.as_os_str().is_empty() {
        return Err(CBG_004.error("Empty output path"));
    }
    // A trailing separator or '/.' can make symlink_metadata follow the final link.
    // Normalize those components without resolving links in the destination.
    let root: PathBuf = path.components().collect();
    if inspect(&root)?.is_some_and(|m| !m.is_dir()) {
        return Err(CBG_004.error(format!("Expected a directory at {}", path.display())));
    }
    Ok(())
}
fn destination(root: &Path, name: &str) -> Result<(PathBuf, Option<fs::Metadata>)> {
    if name.is_empty() || name.contains('\\') || name.split('/').any(|s| s.is_empty()) {
        return Err(CBG_004.error("Expected a relative file name"));
    }
    let mut path = root.to_owned();
    let mut entry = None;
    for part in Path::new(name).components() {
        let Component::Normal(segment) = part else {
            return Err(CBG_004.error(format!("Invalid output path {name}")));
        };
        path.push(segment);
        entry = inspect(&path)?;
    }
    Ok((path, entry))
}
fn replaceable(path: &Path, force: bool) -> Result<()> {
    if !force {
        return Err(CBG_004.error(format!(
            "File {} already exists. Pass --force to regenerate.",
            path.display()
        )));
    }
    let current = fs::read_to_string(path).map_err(io_error)?;
    if current.lines().next() != Some(GENERATED_MARKER) {
        return Err(CBG_004.error(format!(
            "Refusing to overwrite handwritten file {}",
            path.display()
        )));
    }
    Ok(())
}

struct Pending<'a> {
    path: PathBuf,
    name: &'a str,
    text: &'a str,
    replace: bool,
}
impl Pending<'_> {
    fn write(&self) -> io::Result<()> {
        let dir = self.path.parent().expect("file under output directory");
        fs::create_dir_all(dir)
            .and_then(|()| {
                tempfile::Builder::new()
                    .prefix(".colibri-")
                    .tempfile_in(dir)
            })
            .and_then(|mut out| out.write_all(self.text.as_bytes()).map(|()| out))
            .and_then(|out| {
                if self.replace {
                    out.persist(&self.path)
                } else {
                    out.persist_noclobber(&self.path)
                }
                .map(|_| ())
                .map_err(|e| e.error)
            })
    }
}
/// Preflight the entire plan before creating a directory. Each file is written
/// using a temporary sibling and a single rename. Only generated files carrying
/// the exact marker are replaceable. Existing package scaffolding is left alone.
pub fn write_bindings(
    plan: &GeneratedBindings,
    options: &WriteBindingsOptions,
) -> Result<WriteBindingsResult> {
    let root = &options.directory;
    check_directory(root)?;
    let mut paths = BTreeSet::new();
    let mut result = WriteBindingsResult::default();
    let mut pending = vec![];
    let files = plan.files.iter().map(|item| (item, true));
    let scaffold = plan.scaffold.iter().map(|item| (item, false));
    for ((name, text), generated) in files.chain(scaffold) {
        let (path, metadata) = destination(root, name)?;
        if !paths.insert(path.clone()) {
            return Err(CBG_004.error(format!("Duplicate output path {name}")));
        }
        if let Some(info) = &metadata {
            if !info.is_file() {
                return Err(CBG_004.error(format!("Expected a file at {name}")));
            }
            if !generated {
                result.preserved.push(name.clone());
                continue;
            }
            replaceable(&path, options.force)?;
        }
        pending.push(Pending {
            path,
            name,
            text,
            replace: metadata.is_some(),
        });
    }
    for file in &pending {
        if file
            .path
            .ancestors()
            .skip(1)
            .any(|part| paths.contains(part))
        {
            return Err(CBG_004.error(format!("A file blocks {}", file.name)));
        }
    }
    save(pending, result)
}

fn save(pending: Vec<Pending<'_>>, mut result: WriteBindingsResult) -> Result<WriteBindingsResult> {
    for file in pending {
        file.write().map_err(io_error)?;
        result.written.push(file.name.to_owned());
    }
    Ok(result)
}
#[cfg(test)]
#[path = "../tests/unit/output.rs"]
mod tests;
