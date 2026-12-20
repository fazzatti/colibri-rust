use DefaultVerificationArchiveExtractor as Extractor;
use VerificationArchiveFormat as Format;
use flate2::{
    Compression,
    write::{DeflateEncoder, GzEncoder},
};
use std::{error::Error, fs, io::Write, path::Path};
use stellar_colibri_verify::{codes::*, *};
use tempfile::tempdir;
type Source = ResolvedVerificationSource;
type Limits = BuildVerificationLimits;

fn record(name: &str, kind: u8, data: &[u8]) -> Vec<u8> {
    let mut header = vec![0; 512];
    header[..name.len()].copy_from_slice(name.as_bytes());
    header[124..136].copy_from_slice(format!("{:011o}\0", data.len()).as_bytes());
    header[156] = kind;
    header.extend_from_slice(data);
    header.resize(header.len().next_multiple_of(512), 0);
    header
}
fn file(name: &str, data: &[u8]) -> Vec<u8> {
    record(name, b'0', data)
}
fn dir(name: &str) -> Vec<u8> {
    record(name, b'5', b"")
}
fn normal() -> Vec<u8> {
    [
        dir("source/"),
        file("source/Cargo.toml", b"[workspace]"),
        vec![0; 1024],
    ]
    .concat()
}
fn source(bytes: Vec<u8>) -> Source {
    Source::archive("source.tar", bytes, None).unwrap()
}
fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut writer = GzEncoder::new(Vec::new(), Compression::default());
    writer.write_all(bytes).unwrap();
    writer.finish().unwrap()
}
fn pax(key: &str, value: &str) -> Vec<u8> {
    let suffix = format!(" {key}={value}\n");
    let size = suffix.len() + 2;
    assert!((10..100).contains(&size));
    format!("{size}{suffix}").into_bytes()
}
mod directory;
mod paths;
mod tar;
mod zip;
