use super::*;
fn plan(name: &str) -> GeneratedBindings {
    GeneratedBindings {
        files: [(
            name.into(),
            format!("{GENERATED_MARKER}\npub fn generated() {{}}\n"),
        )]
        .into(),
        ..Default::default()
    }
}
fn force(path: &Path) -> WriteBindingsOptions {
    WriteBindingsOptions {
        directory: path.into(),
        force: true,
    }
}

#[test]
fn untouched_obsolete_conveniences() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let existing = dir.join("colibri.rs");
    fs::write(&existing, "custom").unwrap();
    let mut data = plan("mod.rs");
    data.scaffold.insert("README.md".into(), "guide".into());
    let out = write_bindings(&data, &force(dir)).unwrap();
    assert_eq!(fs::read_to_string(existing).unwrap(), "custom");
    assert_eq!(out.written, ["mod.rs", "README.md"]);
}

#[test]
fn writes_nested_modules_and_creates_scaffold_once() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("new");
    let mut data = plan("src/generated/functions.rs");
    data.scaffold.insert("Cargo.toml".into(), "package".into());
    let out = write_bindings(&data, &WriteBindingsOptions::new(&dir)).unwrap();
    assert_eq!(out.written, ["src/generated/functions.rs", "Cargo.toml"]);
    fs::write(dir.join("Cargo.toml"), "handwritten").unwrap();
    data.files
        .get_mut("src/generated/functions.rs")
        .unwrap()
        .push_str("// second");
    let updated = write_bindings(&data, &force(&dir)).unwrap();
    assert_eq!(updated.written, ["src/generated/functions.rs"]);
    assert_eq!(updated.preserved, ["Cargo.toml"]);
    assert!(
        fs::read_to_string(dir.join("src/generated/functions.rs"))
            .unwrap()
            .ends_with("second")
    );
    assert_eq!(
        fs::read_to_string(dir.join("Cargo.toml")).unwrap(),
        "handwritten"
    );
}

#[test]
fn generated_files_need_explicit_force() {
    let temp = tempfile::tempdir().unwrap();
    let opts = WriteBindingsOptions::new(temp.path());
    let data = plan("mod.rs");
    write_bindings(&data, &opts).unwrap();
    assert!(write_bindings(&data, &opts).unwrap_err().is(CBG_004));
}

#[test]
fn handwritten_file_never_replaced() {
    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join("client.rs");
    fs::write(&dest, "pub struct Mine;").unwrap();
    assert!(
        write_bindings(&plan("client.rs"), &force(temp.path()))
            .unwrap_err()
            .is(CBG_004)
    );
    assert_eq!(fs::read_to_string(dest).unwrap(), "pub struct Mine;");
}

#[test]
fn invalid_existing_utf8_is_not_replaceable() {
    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join("mod.rs");
    fs::write(&dest, [255]).unwrap();
    assert!(
        write_bindings(&plan("mod.rs"), &force(temp.path()))
            .unwrap_err()
            .is(CBG_004)
    );
    assert_eq!(fs::read(dest).unwrap(), [255]);
}

#[test]
fn preflight_preserves_os_errors() {
    let temp = tempfile::tempdir().unwrap();
    let mut data = plan("a.rs");
    data.files.insert("invalid\0path".into(), "".into());
    let error = write_bindings(&data, &force(temp.path())).unwrap_err();
    assert!(
        std::error::Error::source(&error)
            .unwrap()
            .is::<std::io::Error>()
    );
    assert!(!temp.path().join("a.rs").exists());
}

#[test]
fn duplicate_scaffold_path_stops_all_writes() {
    let temp = tempfile::tempdir().unwrap();
    let mut data = plan("index.rs");
    data.scaffold.insert("index.rs".into(), "scaffold".into());
    assert!(
        write_bindings(&data, &force(temp.path()))
            .unwrap_err()
            .is(CBG_004)
    );
    assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 0);
}

#[test]
fn planned_file_cannot_be_parent() {
    let temp = tempfile::tempdir().unwrap();
    let mut data = plan("foo/bar.rs");
    data.scaffold.insert("foo".into(), "scaffold".into());
    assert!(
        write_bindings(&data, &force(temp.path()))
            .unwrap_err()
            .is(CBG_004)
    );
    assert!(!temp.path().join("foo").exists());
}

#[test]
fn directory_cannot_be_replaced_with_source() {
    let temp = tempfile::tempdir().unwrap();
    fs::create_dir(temp.path().join("test.rs")).unwrap();
    assert!(
        write_bindings(&plan("test.rs"), &force(temp.path()))
            .unwrap_err()
            .is(CBG_004)
    );
}

#[test]
fn output_directory_cannot_be_file() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("file");
    fs::write(&dir, "no").unwrap();
    assert!(
        write_bindings(&plan("a.rs"), &force(&dir))
            .unwrap_err()
            .is(CBG_004)
    );
}

#[test]
fn requires_directory() {
    assert!(
        write_bindings(&plan("test.rs"), &WriteBindingsOptions::new(""))
            .unwrap_err()
            .is(CBG_004)
    );
}

#[test]
fn empty_name() {
    let temp = tempfile::tempdir().unwrap();
    assert!(
        write_bindings(&plan(""), &force(temp.path()))
            .unwrap_err()
            .is(CBG_004)
    );
}

#[test]
fn absolute_name() {
    let temp = tempfile::tempdir().unwrap();
    assert!(
        write_bindings(&plan("/abs"), &force(temp.path()))
            .unwrap_err()
            .is(CBG_004)
    );
}

#[test]
fn traversal_name() {
    let temp = tempfile::tempdir().unwrap();
    assert!(
        write_bindings(&plan("../test.rs"), &force(temp.path()))
            .unwrap_err()
            .is(CBG_004)
    );
}

#[test]
fn rejects_backslash_paths() {
    let temp = tempfile::tempdir().unwrap();
    assert!(
        write_bindings(&plan("..\\test.rs"), &force(temp.path()))
            .unwrap_err()
            .is(CBG_004)
    );
}
#[cfg(unix)]
#[test]
fn refuses_broken_symbolic_link() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("file.rs");
    std::os::unix::fs::symlink("absent", &file).unwrap();
    assert!(
        write_bindings(&plan("file.rs"), &force(temp.path()))
            .unwrap_err()
            .is(CBG_004)
    );
    assert!(file.is_symlink());
}
#[cfg(unix)]
#[test]
fn blocks_parent_symlink() {
    let temp = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(other.path(), temp.path().join("src")).unwrap();
    assert!(
        write_bindings(&plan("src/lib.rs"), &force(temp.path()))
            .unwrap_err()
            .is(CBG_004)
    );
    assert!(!other.path().join("lib.rs").exists());
}
#[cfg(unix)]
#[test]
fn blocks_root_symlink() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("link");
    std::os::unix::fs::symlink(temp.path(), &dir).unwrap();
    assert!(
        write_bindings(&plan("lib.rs"), &force(&dir))
            .unwrap_err()
            .is(CBG_004)
    );
}
#[cfg(unix)]
#[test]
fn refuses_destination_symlink_even_with_a_trailing_separator() {
    let root = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    let link = root.path().join("link");
    std::os::unix::fs::symlink(other.path(), &link).unwrap();
    let failure = write_bindings(&plan("lib.rs"), &force(&link.join(""))).unwrap_err();
    assert!(failure.is(CBG_004));
    assert!(!other.path().join("lib.rs").exists());
}
#[cfg(unix)]
#[test]
fn refuses_destination_symlink_even_with_an_explicit_dot() {
    let root = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    let link = root.path().join("link");
    std::os::unix::fs::symlink(other.path(), &link).unwrap();
    let failure = write_bindings(&plan("lib.rs"), &force(&link.join("."))).unwrap_err();
    assert!(failure.is(CBG_004));
    assert!(!other.path().join("lib.rs").exists());
}
