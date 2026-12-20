use super::*;
use std::{
    io,
    pin::Pin,
    task::{Context, Poll},
};
use tokio::io::{AsyncRead, ReadBuf};
fn frame(id: u8, payload: &[u8]) -> Vec<u8> {
    let mut data = vec![id, 0, 0, 0];
    data.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    data.extend_from_slice(payload);
    data
}
struct ByteStream(Vec<u8>);
impl AsyncRead for ByteStream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        _: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if !self.0.is_empty() {
            buf.put_slice(&[self.0.remove(0)]);
        }
        Poll::Ready(Ok(()))
    }
}
struct Failed;
impl AsyncRead for Failed {
    fn poll_read(
        self: Pin<&mut Self>,
        _: &mut Context<'_>,
        _: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Poll::Ready(Err(io::Error::other("read failed")))
    }
}

#[test]
fn unframed_text() {
    let out = demultiplex_docker_logs(b"plain", 100).unwrap();
    assert_eq!(out.stdout, "plain");
    assert!(out.stderr.is_empty());
}

#[test]
fn non_frame_header_is_plain_text() {
    let out = demultiplex_docker_logs(b"plain log line", 100).unwrap();
    assert_eq!(out.stdout, "plain log line");
}

#[test]
fn truncates_by_byte_budget() {
    let out = demultiplex_docker_logs(b"too long", 3).unwrap();
    assert_eq!(out.stdout, "too\n[logs truncated by Colibri]");
}

#[test]
fn separates_interleaved_frames() {
    let wire = [frame(1, b"a"), frame(2, b"failure"), frame(1, b"b")].concat();
    let out = demultiplex_docker_logs(&wire, 100).unwrap();
    assert_eq!(out.stdout, "ab");
    assert_eq!(out.stderr, "failure");
}

#[test]
fn rejects_truncated_payload() {
    let bad = frame(1, b"missing");
    assert!(
        demultiplex_docker_logs(&bad[..9], 4)
            .unwrap_err()
            .is(BLDV_026)
    );
}

#[test]
fn rejects_partial_trailing_header() {
    let mut bad = frame(1, b"ok");
    bad.push(1);
    assert!(demultiplex_docker_logs(&bad, 4).unwrap_err().is(BLDV_026));
}

#[test]
fn rejects_malformed_header_after_valid_frame() {
    let wire = [frame(2, b"a"), frame(3, b"b")].concat();
    assert!(demultiplex_docker_logs(&wire, 5).unwrap_err().is(BLDV_026));
}

#[tokio::test]
async fn split_headers_and_payloads_are_reassembled_incrementally() {
    let wire = [frame(1, b""), frame(1, b"hello"), frame(2, b"warning")].concat();
    let result = collect_bounded_docker_log_stream(&mut ByteStream(wire), 5)
        .await
        .unwrap();
    assert_eq!(result.stdout, "hello");
    assert_eq!(result.stderr, "warni\n[logs truncated by Colibri]");
}

#[tokio::test]
async fn streamed_output_is_drained_past_cap() {
    let wire = [frame(1, &vec![0x61; 30000]), frame(2, b"ok")].concat();
    let result = collect_bounded_docker_log_stream(&mut wire.as_slice(), 2)
        .await
        .unwrap();
    assert_eq!(result.stdout, "aa\n[logs truncated by Colibri]");
    assert_eq!(result.stderr, "ok");
}

#[tokio::test]
async fn rejecting_invalid_stream_header() {
    let bad = frame(3, b"hello");
    assert!(
        collect_bounded_docker_log_stream(&mut bad.as_slice(), 2)
            .await
            .unwrap_err()
            .is(BLDV_026)
    );
}

#[tokio::test]
async fn rejecting_truncated_stream() {
    let broken = frame(2, b"warn");
    assert!(
        collect_bounded_docker_log_stream(&mut &broken[..10], 5)
            .await
            .unwrap_err()
            .is(BLDV_026)
    );
}

#[tokio::test]
async fn stream_read_error_is_distinct() {
    let err = collect_bounded_docker_log_stream(&mut Failed, 10)
        .await
        .unwrap_err();
    assert!(err.is(BLDV_026));
}
