use super::*;
use tokio::io::{AsyncRead, AsyncReadExt};

/// Output streams captured separately during a Docker build.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DockerLogs {
    /// Standard output subject to the configured log limit.
    pub stdout: String,
    /// Standard error subject to the configured log limit.
    pub stderr: String,
}
const TRUNCATED: &str = "\n[logs truncated by Colibri]";
#[derive(Default)]
struct Bounded {
    bytes: Vec<u8>,
    truncated: bool,
}
impl Bounded {
    fn append(&mut self, chunk: &[u8], maximum: usize) {
        let count = maximum.saturating_sub(self.bytes.len()).min(chunk.len());
        self.bytes.extend_from_slice(&chunk[..count]);
        self.truncated |= count < chunk.len();
    }
    fn finish(self) -> String {
        let mut text = String::from_utf8_lossy(&self.bytes).into_owned();
        if self.truncated {
            text.push_str(TRUNCATED);
        }
        text
    }
}
#[derive(Default)]
struct Frames {
    stdout: Bounded,
    stderr: Bounded,
    header: [u8; 8],
    offset: usize,
    remaining: usize,
}
fn framed(bytes: &[u8]) -> bool {
    bytes.len() >= 8 && matches!(bytes[..4], [1 | 2, 0, 0, 0])
}
impl Frames {
    fn read_header(&mut self, bytes: &[u8]) -> Result<usize> {
        let count = (8 - self.offset).min(bytes.len());
        self.header[self.offset..self.offset + count].copy_from_slice(&bytes[..count]);
        self.offset += count;
        if self.offset == 8 {
            if !framed(&self.header) {
                return Err(BLDV_026.error("Malformed Docker log header"));
            }
            self.remaining = u32::from_be_bytes(self.header[4..8].try_into().unwrap()) as usize;
            self.offset = 0;
        }
        Ok(count)
    }
    fn push(&mut self, mut bytes: &[u8], maximum: usize) -> Result<()> {
        while !bytes.is_empty() {
            if self.remaining == 0 {
                bytes = &bytes[self.read_header(bytes)?..];
                continue;
            }
            let size = self.remaining.min(bytes.len());
            let out = if self.header[0] == 1 {
                &mut self.stdout
            } else {
                &mut self.stderr
            };
            out.append(&bytes[..size], maximum);
            self.remaining -= size;
            bytes = &bytes[size..];
        }
        Ok(())
    }
    fn finish(self) -> Result<DockerLogs> {
        if self.remaining != 0 || self.offset != 0 {
            return Err(BLDV_026.error("Docker log stream ended inside a frame"));
        }
        Ok(DockerLogs {
            stdout: self.stdout.finish(),
            stderr: self.stderr.finish(),
        })
    }
}
/// Accept a raw CLI buffer or Docker's multiplexed binary log format.
pub fn demultiplex_docker_logs(bytes: &[u8], maximum: usize) -> Result<DockerLogs> {
    let mut frames = Frames::default();
    if framed(bytes) {
        frames.push(bytes, maximum)?;
    } else {
        frames.stdout.append(bytes, maximum);
    }
    frames.finish()
}
/// Drain Docker frames without allocating according to the declared frame length.
pub async fn collect_bounded_docker_log_stream(
    read: &mut (dyn AsyncRead + Unpin + Send),
    maximum: usize,
) -> Result<DockerLogs> {
    let mut frames = Frames::default();
    drain(read, |chunk| frames.push(chunk, maximum)).await?;
    frames.finish()
}
pub(super) async fn read_text(
    read: &mut (dyn AsyncRead + Unpin + Send),
    maximum: usize,
) -> Result<String> {
    let mut text = Bounded::default();
    drain(read, |chunk| {
        text.append(chunk, maximum);
        Ok(())
    })
    .await
    .map(|()| text.finish())
}
async fn drain(
    read: &mut (dyn AsyncRead + Unpin + Send),
    mut consume: impl FnMut(&[u8]) -> Result<()>,
) -> Result<()> {
    let mut buffer = [0; 8192];
    loop {
        let count = read
            .read(&mut buffer)
            .await
            .map_err(|e| BLDV_026.caused_by(e))?;
        if count == 0 {
            return Ok(());
        }
        consume(&buffer[..count])?;
    }
}
