use super::*;
use std::fs;
use tempfile::tempdir;

#[tokio::test]
async fn copies_and_hashes_bounded_archive_source() {
    let mut source = VerificationSource::archive("file.tgz", vec![1, 2, 3]);
    let resolved = ArchiveVerificationSourceProvider
        .resolve(input(&source))
        .await
        .unwrap();
    if let VerificationSource::Archive { bytes, .. } = &mut source {
        bytes.clear()
    }
    let ResolvedSourceContent::Archive { bytes, format, .. } = resolved.content else {
        panic!()
    };
    assert_eq!(&*bytes, &[1, 2, 3]);
    assert_eq!(format, VerificationArchiveFormat::TarGzip);
    assert_eq!(resolved.evidence.sha256, Some(sha256_hex(&[1, 2, 3])));
    assert_eq!(
        resolved.evidence.requested_locator.as_deref(),
        Some("file.tgz")
    );
}

#[tokio::test]
async fn refuses_oversized_input_before_copy() {
    let source = VerificationSource::archive("file.tgz", vec![1, 2]);
    let limits = BuildVerificationLimits {
        max_archive_bytes: 1,
        ..LIMITS
    };
    let result = ArchiveVerificationSourceProvider
        .resolve(VerificationSourceProviderInput {
            limits: &limits,
            ..input(&source)
        })
        .await;
    assert!(result.unwrap_err().is(BLDV_014));
}

#[tokio::test]
async fn refuses_path_on_archive_provider() {
    let err = ArchiveVerificationSourceProvider
        .resolve(input(&VerificationSource::path("file.zip")))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_100));
}

#[tokio::test]
async fn file_source_hashes_exact_local_bytes() {
    let root = tempdir().unwrap();
    let path = root.path().join("repo.zip");
    fs::write(&path, [2, 3]).unwrap();
    let source = VerificationSource::path(&path);
    let resolved = FileVerificationSourceProvider
        .resolve(input(&source))
        .await
        .unwrap();
    assert_eq!(resolved.evidence.kind, SourceKind::Path);
    assert_eq!(
        resolved.evidence.format,
        Some(VerificationArchiveFormat::Zip)
    );
    assert_eq!(resolved.evidence.sha256, Some(sha256_hex(&[2, 3])));
    assert_eq!(
        resolved.evidence.resolved_locator.unwrap(),
        path.to_string_lossy()
    );
}

#[tokio::test]
async fn strict_requires_an_archive_not_directory() {
    let root = tempdir().unwrap();
    let result = FileVerificationSourceProvider
        .resolve(input(&VerificationSource::path(root.path())))
        .await;
    assert!(result.unwrap_err().is(BLDV_011));
}

#[tokio::test]
async fn out_of_band_accepts_directory() {
    let root = tempdir().unwrap();
    let source = VerificationSource::path(root.path());
    let result = FileVerificationSourceProvider
        .resolve(VerificationSourceProviderInput {
            strict: false,
            ..input(&source)
        })
        .await
        .unwrap();
    assert!(matches!(result.content,ResolvedSourceContent::Directory(p) if p==root.path()));
    assert!(result.evidence.sha256.is_none());
}

#[tokio::test]
async fn respects_archive_size_on_disk() {
    let root = tempdir().unwrap();
    let path = root.path().join("repo.zip");
    fs::write(&path, [1, 2]).unwrap();
    let source = VerificationSource::path(path);
    let limits = BuildVerificationLimits {
        max_archive_bytes: 1,
        ..LIMITS
    };
    let result = FileVerificationSourceProvider
        .resolve(VerificationSourceProviderInput {
            limits: &limits,
            ..input(&source)
        })
        .await;
    assert!(result.unwrap_err().is(BLDV_014));
}

#[tokio::test]
async fn distinguishes_missing_local_path() {
    let root = tempdir().unwrap();
    let source = VerificationSource::path(root.path().join("missing"));
    let err = FileVerificationSourceProvider
        .resolve(input(&source))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_011));
}
#[cfg(unix)]
#[tokio::test]
async fn rejects_local_symlink() {
    let root = tempdir().unwrap();
    let link = root.path().join("other");
    std::os::unix::fs::symlink(root.path(), &link).unwrap();
    let source = VerificationSource::path(link);
    let err = FileVerificationSourceProvider
        .resolve(input(&source))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_013));
}
#[cfg(unix)]
#[tokio::test]
async fn rejects_non_file_source() {
    let root = tempdir().unwrap();
    let socket = root.path().join("source.socket");
    let _listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    let err = FileVerificationSourceProvider
        .resolve(input(&VerificationSource::path(&socket)))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_011));
}
#[cfg(unix)]
#[tokio::test]
async fn classifies_file_open_error() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempdir().unwrap();
    let path = root.path().join("file.tar");
    fs::write(&path, [1, 2]).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::File::open(&path).is_err() {
        let err = FileVerificationSourceProvider
            .resolve(input(&VerificationSource::path(&path)))
            .await
            .unwrap_err();
        assert!(err.is(BLDV_047));
    }
}

#[tokio::test]
async fn refuses_url_on_file_provider() {
    let err = FileVerificationSourceProvider
        .resolve(input(&VerificationSource::url("https://example.com")))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_101));
}

#[tokio::test]
async fn router_selects_memory() {
    let source = VerificationSource::archive("a.tar", vec![4, 5]);
    let result = DefaultVerificationSourceProvider::default()
        .resolve(input(&source))
        .await
        .unwrap();
    assert_eq!(result.evidence.kind, SourceKind::Archive);
}

#[tokio::test]
async fn router_selects_local_file() {
    let root = tempdir().unwrap();
    let path = root.path().join("file.tar");
    fs::write(&path, b"hello").unwrap();
    let result = DefaultVerificationSourceProvider::default()
        .resolve(input(&VerificationSource::path(path)))
        .await
        .unwrap();
    assert_eq!(result.evidence.kind, SourceKind::Path);
}
