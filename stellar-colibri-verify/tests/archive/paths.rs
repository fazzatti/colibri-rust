use super::*;

#[test]
fn tar_extension() {
    assert_eq!(
        detect_archive_format("source.TAR?token=abc", None).unwrap(),
        Format::Tar
    );
}

#[test]
fn tar_gzip_extension() {
    assert_eq!(
        detect_archive_format("source.TAR.gz#zip", None).unwrap(),
        Format::TarGzip
    );
}

#[test]
fn tgz_extension() {
    assert_eq!(
        detect_archive_format("file.tgz", None).unwrap(),
        Format::TarGzip
    );
}

#[test]
fn zip_extension() {
    assert_eq!(
        detect_archive_format("file.ZIP", None).unwrap(),
        Format::Zip
    );
}

#[test]
fn explicit_encoding() {
    assert_eq!(
        detect_archive_format("unknown", Some(Format::Zip)).unwrap(),
        Format::Zip
    );
}

#[test]
fn unsupported_extension() {
    assert!(
        detect_archive_format("source.rar", None)
            .unwrap_err()
            .is(BLDV_012)
    );
}

#[test]
fn exact_limit() {
    assert_archive_limit("files", 1, 1).unwrap();
}

#[test]
fn above_limit() {
    let err = assert_archive_limit("files", 2, 1).unwrap_err();
    assert!(err.is(BLDV_014));
    assert_eq!(err.data().unwrap()["maximum"], 1);
}

#[test]
fn overflow_value() {
    assert!(
        assert_archive_limit("files", usize::MAX, 20_000)
            .unwrap_err()
            .is(BLDV_014)
    );
}

#[test]
fn normalized_slashes_and_dot() {
    assert_eq!(
        normalize_archive_path("./source//file/", &Limits::default()).unwrap(),
        "source/file"
    );
}

#[test]
fn empty_name() {
    assert!(
        normalize_archive_path("", &Limits::default())
            .unwrap_err()
            .is(BLDV_013)
    );
}

#[test]
fn root_erased() {
    assert!(
        normalize_archive_path(".", &Limits::default())
            .unwrap_err()
            .is(BLDV_013)
    );
}

#[test]
fn parent_path() {
    assert!(
        normalize_archive_path("../escape", &Limits::default())
            .unwrap_err()
            .is(BLDV_013)
    );
}

#[test]
fn absolute_path() {
    assert!(
        normalize_archive_path("/escape", &Limits::default())
            .unwrap_err()
            .is(BLDV_013)
    );
}

#[test]
fn backslash() {
    assert!(
        normalize_archive_path("source\\file", &Limits::default())
            .unwrap_err()
            .is(BLDV_013)
    );
}

#[test]
fn null_in_path() {
    assert!(
        normalize_archive_path("source/\0temp", &Limits::default())
            .unwrap_err()
            .is(BLDV_013)
    );
}

#[test]
fn path_over_limit() {
    let limits = Limits::default();
    assert!(
        normalize_archive_path(&"x".repeat(limits.max_path_length + 1), &limits)
            .unwrap_err()
            .is(BLDV_013)
    );
}

#[test]
fn drive_prefix() {
    assert!(
        normalize_archive_path("C:/users", &Limits::default())
            .unwrap_err()
            .is(BLDV_013)
    );
}

#[test]
fn escaped_destination() {
    let root = tempdir().unwrap();
    assert!(
        resolve_archive_destination(root.path(), "../escape")
            .unwrap_err()
            .is(BLDV_013)
    );
}

#[test]
fn escaped_manual_entry() {
    let root = tempdir().unwrap();
    let ev = VerificationArchiveEntry {
        path: "../escape".into(),
        bytes: vec![],
        directory: false,
    };
    assert!(
        materialize_archive_entries(root.path(), &[ev])
            .unwrap_err()
            .is(BLDV_013)
    );
}

#[test]
fn existing_file_is_never_replaced() {
    let root = tempdir().unwrap();
    let path = root.path().join("client");
    fs::write(&path, b"old").unwrap();
    let ev = VerificationArchiveEntry {
        path: "client".into(),
        bytes: b"new".to_vec(),
        directory: false,
    };
    assert!(
        materialize_archive_entries(root.path(), &[ev])
            .unwrap_err()
            .is(BLDV_045)
    );
    assert_eq!(fs::read(path).unwrap(), b"old");
}
#[cfg(unix)]
#[test]
fn refuses_symbolic_destination_directory() {
    let base = tempdir().unwrap();
    let target = tempdir().unwrap();
    std::os::unix::fs::symlink(target.path(), base.path().join("link")).unwrap();
    let ev = VerificationArchiveEntry {
        path: "link/data".into(),
        bytes: b"w".to_vec(),
        directory: false,
    };
    assert!(
        materialize_archive_entries(base.path(), &[ev])
            .unwrap_err()
            .is(BLDV_045)
    );
    assert!(!target.path().join("data").exists());
}

#[test]
fn blocked_source_root() {
    let root = tempdir().unwrap();
    fs::write(root.path().join("source"), b"blocked").unwrap();
    let e =
        Extractor::extract_into(&source(normal()), root.path(), &Limits::default()).unwrap_err();
    assert!(e.is(BLDV_045));
}

#[test]
fn blocked_parent() {
    let root = tempdir().unwrap();
    fs::write(root.path().join("blocked"), b"no").unwrap();
    let entry = VerificationArchiveEntry {
        path: "blocked/nested/data".into(),
        bytes: vec![1],
        directory: false,
    };
    assert!(
        materialize_archive_entries(root.path(), &[entry])
            .unwrap_err()
            .is(BLDV_045)
    );
}

#[test]
fn absolute_resolution_error() {
    assert!(
        resolve_archive_destination(Path::new(""), "source")
            .unwrap_err()
            .is(BLDV_045)
    );
}
