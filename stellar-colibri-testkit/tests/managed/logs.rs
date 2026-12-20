use std::{
    io,
    pin::Pin,
    sync::{Arc, Mutex},
    task::{Context, Poll},
};
use stellar_colibri_testkit::*;
use tokio::io::{AsyncRead, ReadBuf};
#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Vec<(LogLevel, String)>>>);
impl Logger for Capture {
    fn log(&self, level: LogLevel, text: &str) {
        self.0.lock().unwrap().push((level, text.into()))
    }
}
fn frame(stream: u8, message: &str) -> Vec<u8> {
    let mut v = vec![stream, 0, 0, 0];
    v.extend_from_slice(&(message.len() as u32).to_be_bytes());
    v.extend_from_slice(message.as_bytes());
    v
}

#[test]
fn multiplexes_stdout_and_stderr() {
    let mut decoder = DockerLogDecoder::default();
    let data = [frame(1, "hello"), frame(2, "error")].concat();
    assert_eq!(decoder.push(&data), ["hello", "error"]);
    assert_eq!(decoder.finish(), None);
}

#[tokio::test]
async fn accepts_plain_text() {
    let log = Capture::default();
    let mut data = b"ready\n".as_slice();
    stream_container_logs(&mut data, &log, LogLevel::Trace).await;
    assert_eq!(*log.0.lock().unwrap(), [(LogLevel::Info, "ready".into())]);
}

#[test]
fn flushes_partial_plain_text_once() {
    let mut d = DockerLogDecoder::default();
    assert!(d.push(b"short").is_empty());
    assert_eq!(d.finish().as_deref(), Some("short"));
    assert_eq!(d.finish(), None);
}

#[test]
fn invalid_header_falls_back_to_plain_text() {
    let mut d = DockerLogDecoder::default();
    assert_eq!(d.push(b"hello world"), ["hello world"]);
}

#[test]
fn refuses_oversize_header_without_allocating_payload() {
    let mut d = DockerLogDecoder::default();
    let header = [1, 0, 0, 0, 1, 0, 0, 0];
    assert_eq!(
        d.push(&header),
        [String::from_utf8_lossy(&header).into_owned()]
    );
    assert!(d.finish().is_none());
}

#[test]
fn splits_utf8_payload_across_reads() {
    let mut d = DockerLogDecoder::default();
    let raw = frame(1, "☼ message");
    assert!(d.push(&raw[..4]).is_empty());
    assert!(d.push(&raw[4..9]).is_empty());
    assert_eq!(d.push(&raw[9..]), ["☼ message"]);
}

#[test]
fn compacts_pending_bytes() {
    let mut d = DockerLogDecoder::default();
    let tail = frame(2, "end");
    let data = [frame(1, "complete"), tail[..7].to_vec()].concat();
    assert_eq!(d.push(&data), ["complete"]);
    assert_eq!(d.push(&tail[7..]), ["end"]);
}

#[test]
fn grows_for_large_partial_frame() {
    let mut d = DockerLogDecoder::default();
    let expected = "a".repeat(24000);
    let raw = frame(1, &expected);
    assert!(d.push(&raw[..1000]).is_empty());
    assert_eq!(d.push(&raw[1000..]), [expected]);
}
struct Broken(bool);
impl AsyncRead for Broken {
    fn poll_read(
        mut self: Pin<&mut Self>,
        _: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if self.0 {
            return Poll::Ready(Err(io::Error::other("stream ended")));
        }
        buf.put_slice(b"tail");
        self.0 = true;
        Poll::Ready(Ok(()))
    }
}

#[tokio::test]
async fn stream_error_flushes_trailing_output() {
    let log = Capture::default();
    stream_container_logs(&mut Broken(false), &log, LogLevel::Info).await;
    assert_eq!(
        *log.0.lock().unwrap(),
        [
            (LogLevel::Error, "stream ended".into()),
            (LogLevel::Info, "tail".into())
        ]
    );
}

#[tokio::test]
async fn silent_suppresses_errors_and_info() {
    let log = Capture::default();
    stream_container_logs(&mut Broken(false), &log, LogLevel::Silent).await;
    assert!(log.0.lock().unwrap().is_empty());
}

#[tokio::test]
async fn drains_a_full_frame_before_eof() {
    let log = Capture::default();
    let data = frame(2, "a line\n");
    stream_container_logs(&mut &data[..], &log, LogLevel::Debug).await;
    assert_eq!(*log.0.lock().unwrap(), [(LogLevel::Info, "a line".into())]);
}

#[tokio::test]
async fn missing_docker_executable_prevents_log_attachment() {
    let command = DockerCommand::default().with_program("/nonexistent/docker-command");
    let e = command.follow("test").unwrap_err();
    assert_eq!(e.code(), "TTO_QKS_003");
}

#[tokio::test]
async fn execution_wraps_missing_client() {
    let command = DockerCommand::default().with_program("/nonexistent/docker-command");
    let e = command.execute(&["version"]).await.unwrap_err();
    assert_eq!(e.code(), "TTO_QKS_002");
}

#[tokio::test]
async fn pull_reports_client_startup_failure() {
    let command = DockerCommand::default().with_program("/nonexistent/docker-command");
    assert!(
        command
            .pull("image", &ConsoleLogger, LogLevel::Info)
            .await
            .is_err()
    );
}
#[cfg(unix)]
#[path = "../support/cli_fixture.rs"]
mod cli_fixture;

#[cfg(unix)]
mod cli {
    use super::cli_fixture::script;
    use super::*;
    #[tokio::test]
    async fn passes_tcp_and_tls_options_before_arguments() {
        let d = tempfile::tempdir().unwrap();
        let binary = script(&d, "printf '%s\\n' \"$@\"");
        let c = DockerCommand::new(DockerConnection::parse("https://docker.test").unwrap())
            .with_program(binary);
        assert_eq!(c.published_host(), "docker.test");
        assert_eq!(
            c.execute(&["inspect", "test name"]).await.unwrap(),
            "--host\ntcp://docker.test:2376\n--tlsverify\ninspect\ntest name"
        );
    }
    #[tokio::test]
    async fn surfaces_daemon_stderr() {
        let d = tempfile::tempdir().unwrap();
        let c = DockerCommand::default().with_program(script(&d, "echo 'daemon busy' >&2\nexit 1"));
        let e = c.execute(&["version"]).await.unwrap_err();
        assert!(e.to_string().contains("daemon busy"));
    }
    #[tokio::test]
    async fn captures_failed_pull_output() {
        let d = tempfile::tempdir().unwrap();
        let c = DockerCommand::default().with_program(script(&d, "echo 'not found' >&2\nexit 1"));
        let e = c
            .pull("image", &ConsoleLogger, LogLevel::Trace)
            .await
            .unwrap_err();
        assert!(e.to_string().contains("not found"));
    }
    #[tokio::test]
    async fn malformed_progress_stream() {
        let d = tempfile::tempdir().unwrap();
        let c = DockerCommand::default().with_program(script(&d, "printf '\\377\\n'"));
        assert!(
            c.pull("image", &ConsoleLogger, LogLevel::Trace)
                .await
                .is_err()
        );
    }
    #[tokio::test]
    async fn progress_is_throttled() {
        let d = tempfile::tempdir().unwrap();
        let log = Capture::default();
        let c = DockerCommand::default().with_program(script(&d, "echo layer1\necho layer2"));
        c.pull("image", &log, LogLevel::Info).await.unwrap();
        assert_eq!(*log.0.lock().unwrap(), [(LogLevel::Info, "layer1".into())]);
    }
    #[tokio::test]
    async fn progress_obeys_log_level() {
        let d = tempfile::tempdir().unwrap();
        let log = Capture::default();
        let c = DockerCommand::default().with_program(script(&d, "echo layer1"));
        c.pull("image", &log, LogLevel::Error).await.unwrap();
        assert!(log.0.lock().unwrap().is_empty());
    }
    #[tokio::test]
    async fn follows_both_cli_streams_and_destroys() {
        let d = tempfile::tempdir().unwrap();
        let log = Capture::default();
        let c=DockerCommand::default().with_program(script(&d,r#"
case "$1 $2" in
  'container create') echo created ;;
  'container inspect') echo '{"Id":"created","Name":"test","State":{"Running":true,"Status":"running"},"Config":{"Image":"quickstart"},"NetworkSettings":{}}' ;;
  'logs --follow') echo 'first log line';echo 'second log line' >&2 ;;
esac"#));
        let options = QuickstartOptions {
            emit_container_logs: true,
            wait_for_services: false,
            ..Default::default()
        };
        let mut q = StellarQuickstart::with_docker(options, Arc::new(c))
            .unwrap()
            .with_logger(log.clone());
        q.start_without_pull().await.unwrap();
        tokio::time::timeout(std::time::Duration::from_secs(3), async {
            while log.0.lock().unwrap().len() < 4 {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        q.destroy().await.unwrap();
        let lines = log.0.lock().unwrap();
        assert!(lines.iter().any(|(_, msg)| msg == "first log line"));
        assert!(lines.iter().any(|(_, msg)| msg == "second log line"));
    }
}

#[tokio::test]
async fn filters_bootstrap_credentials_without_hiding_readiness() {
    let log = Capture::default();
    let mut data = b"network root Secret key: sample\npostgres password: local\nready\n".as_slice();
    stream_container_logs(&mut data, &log, LogLevel::Info).await;
    assert_eq!(
        *log.0.lock().unwrap(),
        [
            (LogLevel::Info, "[credential line omitted]".into()),
            (LogLevel::Info, "[credential line omitted]".into()),
            (LogLevel::Info, "ready".into())
        ]
    );
}

#[tokio::test]
async fn filters_a_password_across_read_boundaries() {
    let log = Capture::default();
    let data = format!("{}passWORD: sample", "a".repeat(8188));
    stream_container_logs(&mut data.as_bytes(), &log, LogLevel::Info).await;
    assert_eq!(
        *log.0.lock().unwrap(),
        [(LogLevel::Info, "[credential line omitted]".into())]
    );
}

#[tokio::test]
async fn recovers_after_an_overlong_docker_log_line() {
    let log = Capture::default();
    let data = format!("{}\nnext", "b".repeat(70000));
    stream_container_logs(&mut data.as_bytes(), &log, LogLevel::Info).await;
    assert_eq!(
        *log.0.lock().unwrap(),
        [
            (LogLevel::Info, "[oversized log line omitted]".into()),
            (LogLevel::Info, "next".into())
        ]
    );
}

#[tokio::test]
async fn never_passes_a_database_uri_to_the_logger() {
    let log = Capture::default();
    let mut data = b"database postgresql://user:test@localhost\n".as_slice();
    stream_container_logs(&mut data, &log, LogLevel::Info).await;
    assert_eq!(
        *log.0.lock().unwrap(),
        [(LogLevel::Info, "[credential line omitted]".into())]
    );
}
