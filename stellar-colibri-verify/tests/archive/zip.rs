use super::*;
fn u16le(out: &mut [u8], at: usize, n: u16) {
    out[at..at + 2].copy_from_slice(&n.to_le_bytes());
}
fn u32le(out: &mut [u8], at: usize, n: u32) {
    out[at..at + 4].copy_from_slice(&n.to_le_bytes());
}
struct Zip {
    bytes: Vec<u8>,
    central: usize,
    end: usize,
}
fn zip(entries: &[(&str, &[u8])], deflate: bool) -> Zip {
    let mut bytes = vec![];
    let mut index = vec![];
    for &(path, content) in entries {
        let data = if deflate {
            let mut encoder = DeflateEncoder::new(vec![], Compression::fast());
            encoder.write_all(content).unwrap();
            encoder.finish().unwrap()
        } else {
            content.to_vec()
        };
        let mut local = vec![0_u8; 30];
        let mut header = vec![0_u8; 46];
        u32le(&mut local, 0, 0x04034b50);
        u16le(&mut local, 4, 20);
        u16le(&mut local, 8, if deflate { 8 } else { 0 });
        u32le(&mut local, 14, crc32fast::hash(content));
        u32le(&mut local, 18, data.len() as u32);
        u32le(&mut local, 22, content.len() as u32);
        u16le(&mut local, 26, path.len() as u16);
        u32le(&mut header, 0, 0x02014b50);
        u16le(&mut header, 4, 3 << 8 | 20);
        header[6..30].copy_from_slice(&local[4..28]);
        u32le(&mut header, 42, bytes.len() as u32);
        index.extend(header);
        index.extend(path.as_bytes());
        bytes.extend(local);
        bytes.extend(path.as_bytes());
        bytes.extend(data);
    }
    let central = bytes.len();
    let size = index.len();
    bytes.extend(index);
    let end = bytes.len();
    bytes.resize(end + 22, 0);
    u32le(&mut bytes, end, 0x06054b50);
    u16le(&mut bytes, end + 8, entries.len() as u16);
    u16le(&mut bytes, end + 10, entries.len() as u16);
    u32le(&mut bytes, end + 12, size as u32);
    u32le(&mut bytes, end + 16, central as u32);
    Zip {
        bytes,
        central,
        end,
    }
}
fn single() -> Zip {
    zip(&[("source/file", b"x")], false)
}

#[test]
fn reject_stored_aggregate_before_second_entry() {
    let mut archive = zip(&[("a/x", b"123"), ("a/y", b"456")], false);
    u32le(&mut archive.bytes, archive.central + 46 + 3 + 42, 40_000);
    let limits = Limits {
        max_extracted_bytes: 5,
        ..Default::default()
    };
    let e = decode_archive(&archive.bytes, Format::Zip, &limits).unwrap_err();
    assert!(e.is(BLDV_061));
    assert!(
        e.source()
            .unwrap()
            .downcast_ref::<ColibriError>()
            .unwrap()
            .is(BLDV_014)
    );
}

#[test]
fn reject_deflated_aggregate_before_second_entry() {
    let mut archive = zip(&[("a/x", b"123"), ("a/y", b"456")], true);
    u32le(&mut archive.bytes, archive.central + 46 + 3 + 42, 40_000);
    let limits = Limits {
        max_extracted_bytes: 5,
        ..Default::default()
    };
    let e = decode_archive(&archive.bytes, Format::Zip, &limits).unwrap_err();
    assert!(e.is(BLDV_061));
    assert!(
        e.source()
            .unwrap()
            .downcast_ref::<ColibriError>()
            .unwrap()
            .is(BLDV_014)
    );
}

#[test]
fn stored_zip() {
    let root = tempdir().unwrap();
    let archive = zip(&[("source/", b""), ("source/Cargo.toml", b"stored")], false);
    let src = Source::archive("a.zip", archive.bytes, None).unwrap();
    let out = Extractor::extract_into(&src, root.path(), &Limits::default()).unwrap();
    assert_eq!(out.files, 2);
    assert_eq!(out.format, Some(Format::Zip));
    assert_eq!(
        fs::read(out.source_directory.join("Cargo.toml")).unwrap(),
        b"stored"
    );
}

#[test]
fn deflated_zip() {
    let root = tempdir().unwrap();
    let archive = zip(
        &[("source/", b""), ("source/Cargo.toml", b"deflated")],
        true,
    );
    let src = Source::archive("a.zip", archive.bytes, None).unwrap();
    let out = Extractor::extract_into(&src, root.path(), &Limits::default()).unwrap();
    assert_eq!(out.files, 2);
    assert_eq!(out.extracted_bytes, 8);
    assert_eq!(
        fs::read(out.source_directory.join("Cargo.toml")).unwrap(),
        b"deflated"
    );
}

#[test]
fn count_preflight() {
    let limits = Limits {
        max_files: 0,
        ..Default::default()
    };
    let e = decode_archive(&single().bytes, Format::Zip, &limits).unwrap_err();
    assert!(e.is(BLDV_061));
    assert!(
        e.source()
            .unwrap()
            .downcast_ref::<ColibriError>()
            .unwrap()
            .is(BLDV_014)
    );
}

#[test]
fn individual_entry_limit() {
    let limits = Limits {
        max_file_bytes: 0,
        ..Default::default()
    };
    let e = decode_archive(&single().bytes, Format::Zip, &limits).unwrap_err();
    assert!(e.is(BLDV_061));
    assert!(
        e.source()
            .unwrap()
            .downcast_ref::<ColibriError>()
            .unwrap()
            .is(BLDV_014)
    );
}

#[test]
fn inflate_no_more_than_claimed() {
    let mut f = zip(&[("a/b", b"abcdef")], true);
    u32le(&mut f.bytes, f.central + 24, 1);
    let e = decode_archive(&f.bytes, Format::Zip, &Limits::default()).unwrap_err();
    assert!(e.is(BLDV_061));
    assert!(
        e.source()
            .unwrap()
            .downcast_ref::<ColibriError>()
            .unwrap()
            .is(BLDV_014)
    );
}

#[test]
fn missing_eocd() {
    assert!(
        decode_archive(&[1, 2, 3], Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_061)
    );
}

#[test]
fn encrypted() {
    let mut f = single();
    u16le(&mut f.bytes, f.central + 8, 1);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_097)
    );
}

#[test]
fn unsupported_method() {
    let mut f = single();
    u16le(&mut f.bytes, f.central + 10, 9);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_097)
    );
}

#[test]
fn symlink_is_special() {
    let mut f = single();
    u32le(&mut f.bytes, f.central + 38, 0o120000 << 16);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_097)
    );
}

#[test]
fn corrupt_crc() {
    let mut f = single();
    u32le(&mut f.bytes, f.central + 16, 0);
    let e = decode_archive(&f.bytes, Format::Zip, &Limits::default()).unwrap_err();
    assert!(e.is(BLDV_096));
    assert_eq!(e.data().unwrap()["path"], "source/file");
}

#[test]
fn rejects_legacy_filename_encoding() {
    let f = zip(&[("source/é.txt", b"text")], false);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_097)
    );
}

#[test]
fn invalid_utf8_name() {
    let mut f = single();
    f.bytes[f.central + 46] = 255;
    u16le(&mut f.bytes, f.central + 8, 0x800);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_097)
    );
}

#[test]
fn supports_explicit_utf8() {
    let mut f = zip(&[("source/é.txt", b"text")], false);
    u16le(&mut f.bytes, f.central + 8, 0x800);
    u16le(&mut f.bytes, 6, 0x800);
    assert_eq!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default()).unwrap()[0].path,
        "source/é.txt"
    );
}

#[test]
fn multi_disk() {
    let mut f = single();
    u16le(&mut f.bytes, f.end + 4, 1);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_097)
    );
}

#[test]
fn central_disk_non_zero() {
    let mut f = single();
    u16le(&mut f.bytes, f.end + 6, 1);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_097)
    );
}

#[test]
fn disk_count_not_total() {
    let mut f = single();
    u16le(&mut f.bytes, f.end + 8, 0);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_097)
    );
}

#[test]
fn zip64_entry_count() {
    let mut f = single();
    u16le(&mut f.bytes, f.end + 8, 0xffff);
    u16le(&mut f.bytes, f.end + 10, 0xffff);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_097)
    );
}

#[test]
fn zip64_directory_size() {
    let mut f = single();
    u32le(&mut f.bytes, f.end + 12, u32::MAX);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_097)
    );
}

#[test]
fn zip64_directory_offset() {
    let mut f = single();
    u32le(&mut f.bytes, f.end + 16, u32::MAX);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_097)
    );
}

#[test]
fn directory_outside_archive() {
    let mut f = single();
    u32le(&mut f.bytes, f.end + 12, (f.end - f.central + 1) as u32);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_061)
    );
}

#[test]
fn central_signature() {
    let mut f = single();
    u32le(&mut f.bytes, f.central, 0);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_061)
    );
}

#[test]
fn oversized_filename() {
    let mut f = single();
    u16le(&mut f.bytes, f.central + 28, u16::MAX);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_061)
    );
}

#[test]
fn invalid_local_signature() {
    let mut f = single();
    u32le(&mut f.bytes, f.central + 42, 1);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_061)
    );
}

#[test]
fn local_payload_crosses_directory() {
    let mut f = single();
    u32le(&mut f.bytes, f.central + 20, 300);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_061)
    );
}

#[test]
fn inconsistent_stored_size() {
    let mut f = single();
    u32le(&mut f.bytes, f.central + 24, 2);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_061)
    );
}

#[test]
fn inconsistent_inflated_size() {
    let mut f = zip(&[("a/b", b"text")], true);
    u32le(&mut f.bytes, f.central + 24, 9);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_061)
    );
}

#[test]
fn directory_offset_exceeds_length() {
    let mut f = single();
    u32le(&mut f.bytes, f.end + 16, 5000);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_061)
    );
}

#[test]
fn short_directory_descriptor() {
    let mut f = single();
    u32le(&mut f.bytes, f.end + 12, 30);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_061)
    );
}

#[test]
fn local_descriptor_missing() {
    let mut f = single();
    u32le(&mut f.bytes, f.central + 42, 1000);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_061)
    );
}

#[test]
fn hidden_directory_entry() {
    let mut f = single();
    u16le(&mut f.bytes, f.end + 8, 0);
    u16le(&mut f.bytes, f.end + 10, 0);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_061)
    );
}

#[test]
fn wrong_comment_length() {
    let mut f = single();
    u16le(&mut f.bytes, f.end + 20, 80);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_061)
    );
}

#[test]
fn conflicting_compression() {
    let mut f = single();
    u16le(&mut f.bytes, 8, 8);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_061)
    );
}

#[test]
fn conflicting_local_encryption() {
    let mut f = single();
    u16le(&mut f.bytes, 6, 1);
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_061)
    );
}

#[test]
fn conflicting_local_name() {
    let mut f = single();
    f.bytes[30] = b'Z';
    assert!(
        decode_archive(&f.bytes, Format::Zip, &Limits::default())
            .unwrap_err()
            .is(BLDV_061)
    );
}

#[test]
fn dos_directory() {
    let mut f = zip(&[("source", b"")], false);
    u16le(&mut f.bytes, f.central + 4, 20);
    u32le(&mut f.bytes, f.central + 38, 0x10);
    let tmp = tempdir().unwrap();
    let source = Source::archive("a.zip", f.bytes, None).unwrap();
    let out = Extractor::extract_into(&source, tmp.path(), &Limits::default()).unwrap();
    assert_eq!(out.files, 1);
    assert!(out.source_directory.is_dir());
}

#[test]
fn unix_directory() {
    let mut f = zip(&[("source", b"")], false);
    u32le(&mut f.bytes, f.central + 38, 0o040000 << 16);
    assert!(decode_archive(&f.bytes, Format::Zip, &Limits::default()).unwrap()[0].directory);
}

#[test]
fn unix_file_with_dos_attribute() {
    let mut f = single();
    u32le(&mut f.bytes, f.central + 38, (0o100000 << 16) | 0x10);
    assert!(!decode_archive(&f.bytes, Format::Zip, &Limits::default()).unwrap()[0].directory);
}
