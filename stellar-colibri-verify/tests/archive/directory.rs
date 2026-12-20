use super::*;

#[tokio::test]
async fn copied_source_is_independent() {
    let input = tempdir().unwrap();
    let workspace = tempdir().unwrap();
    fs::create_dir(input.path().join("src")).unwrap();
    fs::write(input.path().join("src/lib.rs"), b"contract").unwrap();
    let directory = Source::directory(input.path());
    let result = Extractor
        .extract(VerificationArchiveExtractorInput {
            source: &directory,
            workspace_directory: workspace.path(),
            limits: &Limits::default(),
        })
        .await
        .unwrap();
    assert_eq!(result.files, 2);
    assert_eq!(result.extracted_bytes, 8);
    assert!(result.format.is_none());
    fs::write(result.source_directory.join("src/lib.rs"), "modified").unwrap();
    assert_eq!(
        fs::read(input.path().join("src/lib.rs")).unwrap(),
        b"contract"
    );
}

#[test]
fn missing_root() {
    let dir = tempdir().unwrap();
    let source = Source::directory(dir.path().join("missing"));
    let err = Extractor::extract_into(&source, dir.path(), &Limits::default()).unwrap_err();
    assert!(err.is(BLDV_065));
}

#[test]
fn invalid_root_kind() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("config.toml");
    fs::write(&file, "").unwrap();
    let err = Extractor::extract_into(&Source::directory(file), dir.path(), &Limits::default())
        .unwrap_err();
    assert!(err.is(BLDV_013));
}
#[cfg(unix)]
#[test]
fn symbolic_link_child() {
    let input = tempdir().unwrap();
    let dir = tempdir().unwrap();
    std::os::unix::fs::symlink(dir.path(), input.path().join("external")).unwrap();
    let err = Extractor::extract_into(
        &Source::directory(input.path()),
        dir.path(),
        &Limits::default(),
    )
    .unwrap_err();
    assert!(err.is(BLDV_013));
    assert!(!dir.path().join("source").exists());
}
#[cfg(unix)]
#[test]
fn symbolic_link_root() {
    let input = tempdir().unwrap();
    let dir = tempdir().unwrap();
    let root = dir.path().join("link");
    std::os::unix::fs::symlink(input.path(), &root).unwrap();
    let err = Extractor::extract_into(&Source::directory(root), dir.path(), &Limits::default())
        .unwrap_err();
    assert!(err.is(BLDV_013));
}
#[cfg(unix)]
#[test]
fn non_utf8_path() {
    use std::os::unix::ffi::OsStrExt;
    // APFS does not permit creating this name. Validate the original raw OsStr.
    let path = Path::new(std::ffi::OsStr::from_bytes(&[0xff]));
    let err = normalize_source_path(path, &Limits::default()).unwrap_err();
    assert!(err.is(BLDV_013));
}

#[test]
fn directory_file_count() {
    let input = tempdir().unwrap();
    let dir = tempdir().unwrap();
    fs::write(input.path().join("x"), "").unwrap();
    let limits = Limits {
        max_files: 0,
        ..Default::default()
    };
    let err =
        Extractor::extract_into(&Source::directory(input.path()), dir.path(), &limits).unwrap_err();
    assert!(err.is(BLDV_065));
    assert!(
        err.source()
            .unwrap()
            .downcast_ref::<ColibriError>()
            .unwrap()
            .is(BLDV_014)
    );
}

#[test]
fn directory_file_bytes() {
    let input = tempdir().unwrap();
    let dir = tempdir().unwrap();
    fs::write(input.path().join("x"), "abc").unwrap();
    let limits = Limits {
        max_file_bytes: 1,
        ..Default::default()
    };
    let err =
        Extractor::extract_into(&Source::directory(input.path()), dir.path(), &limits).unwrap_err();
    assert!(err.is(BLDV_065));
    assert!(
        err.source()
            .unwrap()
            .downcast_ref::<ColibriError>()
            .unwrap()
            .is(BLDV_014)
    );
}

#[test]
fn directory_aggregate_bytes() {
    let input = tempdir().unwrap();
    let dir = tempdir().unwrap();
    fs::write(input.path().join("x"), "abc").unwrap();
    fs::write(input.path().join("y"), "def").unwrap();
    let limits = Limits {
        max_extracted_bytes: 5,
        ..Default::default()
    };
    let err =
        Extractor::extract_into(&Source::directory(input.path()), dir.path(), &limits).unwrap_err();
    assert!(err.is(BLDV_065));
    assert!(!dir.path().join("source").exists());
}

#[test]
fn directory_path_length() {
    let input = tempdir().unwrap();
    let dir = tempdir().unwrap();
    fs::write(input.path().join("some-file"), "").unwrap();
    let limits = Limits {
        max_path_length: 2,
        ..Default::default()
    };
    let err =
        Extractor::extract_into(&Source::directory(input.path()), dir.path(), &limits).unwrap_err();
    assert!(err.is(BLDV_013));
}

#[test]
fn read_only_workspace_obstacle() {
    let input = tempdir().unwrap();
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("source"), "occupied").unwrap();
    let err = Extractor::extract_into(
        &Source::directory(input.path()),
        dir.path(),
        &Limits::default(),
    )
    .unwrap_err();
    assert!(err.is(BLDV_065));
    assert!(
        err.source()
            .unwrap()
            .downcast_ref::<ColibriError>()
            .unwrap()
            .is(BLDV_045)
    );
}

#[test]
fn source_debug_contains_no_archive_bytes() {
    let src = Source::archive("a.tar", b"secret".to_vec(), None).unwrap();
    let debug = format!("{src:?}");
    assert!(!debug.contains("secret"));
    assert!(debug.contains("sha256"));
}
