//! Incremental decoding for Docker multiplexed streams and plain CLI output.
use crate::{LogLevel, Logger};
use std::sync::Arc;
use tokio::{
    io::{AsyncRead, AsyncReadExt},
    process::Child,
    task::JoinHandle,
};

/// Stateful decoder for partial Docker multiplexed frames and plain log streams.
#[derive(Default)]
pub struct DockerLogDecoder(Vec<u8>);
const MAX_PAYLOAD: usize = 8 * 1024 * 1024;
impl DockerLogDecoder {
    /// Decode complete frames, retaining a partial header or payload. Unknown
    /// formats fall back to plain text instead of allocating an untrusted length.
    pub fn push(&mut self, bytes: &[u8]) -> Vec<String> {
        self.0.extend_from_slice(bytes);
        let mut cursor = 0;
        let mut messages = vec![];
        while self.0.len() - cursor >= 8 {
            let unread = &self.0[cursor..];
            let len =
                u32::from_be_bytes(unread[4..8].try_into().expect("eight byte header")) as usize;
            if !matches!(unread[..4], [1 | 2, 0, 0, 0]) || len > MAX_PAYLOAD {
                messages.push(String::from_utf8_lossy(unread).into_owned());
                cursor = self.0.len();
                break;
            }
            if unread.len() < len + 8 {
                break;
            }
            messages.push(String::from_utf8_lossy(&unread[8..8 + len]).into_owned());
            cursor += len + 8;
        }
        self.0.drain(..cursor);
        messages
    }
    /// Flush plain output shorter than a header and any partial final frame.
    pub fn finish(&mut self) -> Option<String> {
        if self.0.is_empty() {
            return None;
        }
        let value = String::from_utf8_lossy(&self.0).into_owned();
        self.0.clear();
        Some(value)
    }
}

// A Quickstart bootstrap can print its local database credentials and network
// root seed. Reassemble complete lines across arbitrary CLI reads before filtering.
#[derive(Default)]
struct Lines {
    line: String,
    discarded: bool,
}
impl Lines {
    fn push(&mut self, data: &str, logger: &dyn Logger) {
        for part in data.split_inclusive('\n') {
            if self.line.len() + part.len() > 64 * 1024 {
                self.discarded = true;
            }
            if !self.discarded {
                self.line.push_str(part);
            }
            if part.ends_with('\n') {
                self.finish(logger);
            }
        }
    }
    fn finish(&mut self, logger: &dyn Logger) {
        let lowered = self.line.to_ascii_lowercase();
        if self.discarded {
            logger.log(LogLevel::Info, "[oversized log line omitted]");
        } else if [
            "password",
            "secret",
            "postgres://",
            "postgresql://",
            "private key",
        ]
        .iter()
        .any(|text| lowered.contains(text))
        {
            logger.log(LogLevel::Info, "[credential line omitted]");
        } else if !self.line.is_empty() {
            logger.log(LogLevel::Info, self.line.trim_end());
        }
        self.discarded = false;
        self.line.clear();
    }
}

/// Drain Docker output one line at a time. Omit known Quickstart credentials
/// and lines over 64 KiB. Custom images can still emit sensitive information.
pub async fn stream_container_logs(
    source: &mut (dyn AsyncRead + Send + Unpin),
    logger: &dyn Logger,
    threshold: LogLevel,
) {
    let mut decoder = DockerLogDecoder::default();
    let mut buffer = [0; 8192];
    let mut lines = Lines::default();
    let mut emit = |text: &str| {
        if threshold <= LogLevel::Info {
            lines.push(text, logger)
        }
    };
    loop {
        match source.read(&mut buffer).await {
            Ok(0) => break,
            Ok(n) => {
                for text in decoder.push(&buffer[..n]) {
                    emit(&text)
                }
            }
            Err(e) => {
                if threshold <= LogLevel::Error {
                    logger.log(LogLevel::Error, &e.to_string());
                }
                break;
            }
        }
    }
    if let Some(tail) = decoder.finish() {
        emit(&tail)
    }
    lines.finish(logger);
}

pub(super) struct Follower {
    child: Child,
    readers: Vec<JoinHandle<()>>,
}
impl Follower {
    pub fn new(mut child: Child, logger: Arc<dyn Logger>, threshold: LogLevel) -> Self {
        let mut readers = vec![];
        let mut attach = |mut source: Box<dyn AsyncRead + Send + Unpin>| {
            let logger = logger.clone();
            readers.push(tokio::spawn(async move {
                stream_container_logs(&mut source, logger.as_ref(), threshold).await
            }));
        };
        if let Some(stdout) = child.stdout.take() {
            attach(Box::new(stdout))
        }
        if let Some(stderr) = child.stderr.take() {
            attach(Box::new(stderr))
        }
        Self { child, readers }
    }
}
impl Drop for Follower {
    fn drop(&mut self) {
        let _ = self.child.start_kill();
        for task in &self.readers {
            task.abort();
        }
    }
}
