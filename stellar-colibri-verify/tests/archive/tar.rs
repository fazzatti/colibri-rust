use super::*;

#[tokio::test]
async fn extract_tar() {
    let root = tempdir().unwrap();
    let archive = source(normal());
    let out = Extractor
        .extract(VerificationArchiveExtractorInput {
            source: &archive,
            workspace_directory: root.path(),
            limits: &Limits::default(),
        })
        .await
        .unwrap();
    assert_eq!(out.files, 2);
    assert_eq!(out.format, Some(Format::Tar));
    assert_eq!(out.extracted_bytes, 11);
    assert_eq!(
        fs::read(out.source_directory.join("Cargo.toml")).unwrap(),
        b"[workspace]"
    );
}

#[test]
fn extract_gzip() {
    let root = tempdir().unwrap();
    let archive = Source::archive("a.tgz", gzip(&normal()), None).unwrap();
    let out = Extractor::extract_into(&archive, root.path(), &Limits::default()).unwrap();
    assert_eq!(out.files, 2);
    assert_eq!(out.format, Some(Format::TarGzip));
    assert_eq!(
        fs::read(out.source_directory.join("Cargo.toml")).unwrap(),
        b"[workspace]"
    );
}

#[test]
fn binary_size() {
    let mut raw = normal();
    raw[636..648].fill(0);
    raw[636] = 0x80;
    raw[647] = 11;
    let entries = decode_archive(&raw, Format::Tar, &Limits::default()).unwrap();
    assert_eq!(entries[1].bytes, b"[workspace]");
}

#[test]
fn missing_number_and_default_type() {
    let mut raw = normal();
    raw[124..136].fill(0);
    raw[512 + 156] = 0;
    let entries = decode_archive(&raw, Format::Tar, &Limits::default()).unwrap();
    assert!(entries[0].directory);
    assert_eq!(entries[1].bytes, b"[workspace]");
}

#[test]
fn ustar_prefix() {
    let mut raw = file("Cargo.toml", b"text");
    raw[345..351].copy_from_slice(b"source");
    let entries = decode_archive(&raw, Format::Tar, &Limits::default()).unwrap();
    assert_eq!(entries[0].path, "source/Cargo.toml");
}

#[test]
fn gnu_long_name() {
    let archive = [
        record("././@LongLink", b'L', b"source/long.txt\0"),
        file("placeholder", b"gnu"),
    ]
    .concat();
    let entries = decode_archive(&archive, Format::Tar, &Limits::default()).unwrap();
    assert_eq!(entries[0].path, "source/long.txt");
    assert_eq!(entries.len(), 1);
}

#[test]
fn pax_path() {
    let raw = [
        record("PaxHeader", b'x', &pax("path", "source/pax.txt")),
        file("placeholder", b"pax"),
    ]
    .concat();
    let entries = decode_archive(&raw, Format::Tar, &Limits::default()).unwrap();
    assert_eq!(entries[0].path, "source/pax.txt");
}

#[test]
fn pax_without_space() {
    let raw = [
        record("PaxHeader", b'x', b"invalid"),
        file("source/fallback.txt", b"ok"),
    ]
    .concat();
    let entries = decode_archive(&raw, Format::Tar, &Limits::default()).unwrap();
    assert_eq!(entries[0].path, "source/fallback.txt");
}

#[test]
fn pax_comment_keeps_name() {
    let raw = [
        record("PaxHeader", b'x', &pax("comment", "ignored")),
        file("source/fallback", b"ok"),
    ]
    .concat();
    let entries = decode_archive(&raw, Format::Tar, &Limits::default()).unwrap();
    assert_eq!(entries[0].path, "source/fallback");
}

#[test]
fn pax_global_comment() {
    let raw = [
        record("global", b'g', &pax("comment", "metadata")),
        file("source/client", b"ok"),
    ]
    .concat();
    let entries = decode_archive(&raw, Format::Tar, &Limits::default()).unwrap();
    assert_eq!(entries[0].path, "source/client");
}

#[test]
fn pax_invalid_number() {
    let raw = [
        record("PaxHeader", b'x', b"abc value"),
        file("source/file", b"ok"),
    ]
    .concat();
    assert_eq!(
        decode_archive(&raw, Format::Tar, &Limits::default()).unwrap()[0].path,
        "source/file"
    );
}

#[test]
fn pax_zero_count_does_not_hang() {
    let raw = [
        record("PaxHeader", b'x', b"0 value"),
        file("source/file", b"ok"),
    ]
    .concat();
    assert_eq!(
        decode_archive(&raw, Format::Tar, &Limits::default()).unwrap()[0].path,
        "source/file"
    );
}

#[test]
fn pax_oversized_record() {
    let raw = [
        record("PaxHeader", b'x', b"99 value"),
        file("source/file", b"ok"),
    ]
    .concat();
    assert_eq!(
        decode_archive(&raw, Format::Tar, &Limits::default()).unwrap()[0].path,
        "source/file"
    );
}

#[test]
fn global_pax_path_is_unsafe() {
    let raw = [
        record("global", b'g', &pax("path", "source/forced")),
        file("source/original", b"ok"),
    ]
    .concat();
    assert!(
        decode_archive(&raw, Format::Tar, &Limits::default())
            .unwrap_err()
            .is(BLDV_013)
    );
}

#[test]
fn truncated_size() {
    let mut raw = normal();
    raw[124..136].copy_from_slice(b"77777777777\0");
    assert!(
        decode_archive(&raw, Format::Tar, &Limits::default())
            .unwrap_err()
            .is(BLDV_013)
    );
}

#[test]
fn malformed_gzip() {
    assert!(
        decode_archive(&[1, 2, 3], Format::TarGzip, &Limits::default())
            .unwrap_err()
            .is(BLDV_043)
    );
}

#[test]
fn impossible_binary_size() {
    let mut raw = normal();
    raw[124..136].fill(255);
    assert!(
        decode_archive(&raw, Format::Tar, &Limits::default())
            .unwrap_err()
            .is(BLDV_013)
    );
}

#[test]
fn nonnumeric_size() {
    let mut raw = normal();
    raw[124] = b'x';
    assert!(
        decode_archive(&raw, Format::Tar, &Limits::default())
            .unwrap_err()
            .is(BLDV_013)
    );
}

#[test]
fn invalid_utf8_size() {
    let mut raw = normal();
    raw[125] = 255;
    assert!(
        decode_archive(&raw, Format::Tar, &Limits::default())
            .unwrap_err()
            .is(BLDV_013)
    );
}

#[test]
fn invalid_utf8_name() {
    let mut raw = normal();
    raw[1] = 255;
    assert!(
        decode_archive(&raw, Format::Tar, &Limits::default())
            .unwrap_err()
            .is(BLDV_013)
    );
}

#[test]
fn invalid_utf8_prefix() {
    let mut raw = normal();
    raw[345] = 255;
    assert!(
        decode_archive(&raw, Format::Tar, &Limits::default())
            .unwrap_err()
            .is(BLDV_013)
    );
}

#[test]
fn invalid_utf8_long_path() {
    let raw = record("gnu", b'L', &[255]);
    assert!(
        decode_archive(&raw, Format::Tar, &Limits::default())
            .unwrap_err()
            .is(BLDV_013)
    );
}

#[test]
fn archive_traversal() {
    let root = tempdir().unwrap();
    let bytes = [file("source/ok", b"ok"), file("source/../../escape", b"no")].concat();
    let e = Extractor::extract_into(&source(bytes), root.path(), &Limits::default()).unwrap_err();
    assert!(e.is(BLDV_013));
    assert!(!root.path().join("source").exists());
}

#[test]
fn reject_link() {
    let raw = record("link", b'2', b"");
    let e = decode_archive(&raw, Format::Tar, &Limits::default()).unwrap_err();
    assert!(e.is(BLDV_013));
}

#[test]
fn reject_hard_link() {
    let raw = record("link", b'1', b"");
    assert!(
        decode_archive(&raw, Format::Tar, &Limits::default())
            .unwrap_err()
            .is(BLDV_013)
    );
}

#[test]
fn duplicate_normalized_name() {
    let root = tempdir().unwrap();
    let bytes = [file("a/b", b"x"), file("a/./b", b"y")].concat();
    let e = Extractor::extract_into(&source(bytes), root.path(), &Limits::default()).unwrap_err();
    assert!(e.is(BLDV_062));
}

#[test]
fn mixed_file_and_dir() {
    let root = tempdir().unwrap();
    let bytes = [file("a/b", b"x"), dir("a/b/")].concat();
    let e = Extractor::extract_into(&source(bytes), root.path(), &Limits::default()).unwrap_err();
    assert!(e.is(BLDV_063));
}

#[test]
fn file_before_child() {
    let root = tempdir().unwrap();
    let bytes = [file("a/b", b"x"), file("a/b/c", b"y")].concat();
    let e = Extractor::extract_into(&source(bytes), root.path(), &Limits::default()).unwrap_err();
    assert!(e.is(BLDV_063));
}

#[test]
fn child_before_file() {
    let root = tempdir().unwrap();
    let bytes = [file("a/b/c", b"y"), file("a/b", b"x")].concat();
    let e = Extractor::extract_into(&source(bytes), root.path(), &Limits::default()).unwrap_err();
    assert!(e.is(BLDV_063));
}

#[test]
fn two_roots() {
    let root = tempdir().unwrap();
    let bytes = [file("a/x", b"x"), file("b/y", b"y")].concat();
    let e = Extractor::extract_into(&source(bytes), root.path(), &Limits::default()).unwrap_err();
    assert!(e.is(BLDV_015));
}

#[test]
fn file_at_root() {
    let root = tempdir().unwrap();
    let e = Extractor::extract_into(&source(file("a", b"x")), root.path(), &Limits::default())
        .unwrap_err();
    assert!(e.is(BLDV_015));
}

#[test]
fn empty_tar() {
    let root = tempdir().unwrap();
    let e = Extractor::extract_into(&source(vec![]), root.path(), &Limits::default()).unwrap_err();
    assert!(e.is(BLDV_015));
}

#[test]
fn archive_limit() {
    let limits = Limits {
        max_archive_bytes: 1,
        ..Default::default()
    };
    let root = tempdir().unwrap();
    let e = Extractor::extract_into(&source(normal()), root.path(), &limits).unwrap_err();
    assert!(e.is(BLDV_014));
    assert_eq!(e.data().unwrap()["limit"], "archive byte");
}

#[test]
fn entry_count_limit() {
    let limits = Limits {
        max_files: 1,
        ..Default::default()
    };
    assert!(
        decode_archive(&normal(), Format::Tar, &limits)
            .unwrap_err()
            .is(BLDV_014)
    );
}

#[test]
fn file_limit() {
    let limits = Limits {
        max_file_bytes: 1,
        ..Default::default()
    };
    let e = decode_archive(&normal(), Format::Tar, &limits).unwrap_err();
    assert!(e.is(BLDV_014));
    assert_eq!(e.data().unwrap()["limit"], "individual file byte");
}

#[test]
fn total_limit() {
    let limits = Limits {
        max_extracted_bytes: 1,
        ..Default::default()
    };
    let e = decode_archive(&normal(), Format::Tar, &limits).unwrap_err();
    assert!(e.is(BLDV_014));
    assert_eq!(e.data().unwrap()["limit"], "extracted byte");
}

#[test]
fn path_limit() {
    let limits = Limits {
        max_path_length: 2,
        ..Default::default()
    };
    let root = tempdir().unwrap();
    let e = Extractor::extract_into(&source(normal()), root.path(), &limits).unwrap_err();
    assert!(e.is(BLDV_013));
}

#[test]
fn gzip_inflation_budget() {
    let limits = Limits {
        max_files: 1,
        max_extracted_bytes: 1,
        ..Default::default()
    };
    let e = decode_archive(&gzip(&normal()), Format::TarGzip, &limits).unwrap_err();
    assert!(e.is(BLDV_043));
    assert!(
        e.source()
            .unwrap()
            .downcast_ref::<ColibriError>()
            .unwrap()
            .is(BLDV_014)
    );
}
