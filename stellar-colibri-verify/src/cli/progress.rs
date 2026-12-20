use super::*;
use std::{sync::Mutex, time::Duration};
use tokio::task::JoinHandle;

/// Write an unmodified terminal fragment, including cursor movement.
pub type RawWriter = Arc<dyn Fn(&str) + Send + Sync>;
const CLEAR: &str = "\r\x1b[2K";
const FRAMES: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
struct Frame {
    status: String,
    index: usize,
    stopped: bool,
    write: RawWriter,
}
impl Frame {
    fn draw(&mut self, status: Option<String>) {
        if self.stopped {
            return;
        }
        if let Some(status) = status {
            self.status = status;
        }
        (self.write)(&format!("{CLEAR}{} {}", FRAMES[self.index], self.status));
        self.index = (self.index + 1) % FRAMES.len();
    }
}
/// An in-place terminal indicator. Dropping the owner cancels the timer
/// and clears the line, including when a verification future is dropped.
pub struct BuildVerificationSpinner {
    frame: Arc<Mutex<Frame>>,
    task: JoinHandle<()>,
}
impl BuildVerificationSpinner {
    /// Start on the current Tokio runtime.
    pub fn new(write: RawWriter) -> Self {
        let mut current = Frame {
            status: "Verifying contract build…".into(),
            index: 0,
            stopped: false,
            write,
        };
        current.draw(None);
        let frame = Arc::new(Mutex::new(current));
        let shared = frame.clone();
        let task = tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_millis(80)).await;
                shared.lock().unwrap().draw(None);
            }
        });
        Self { frame, task }
    }
    /// Change the text displayed on subsequent progress ticks.
    pub fn update(&self, status: impl Into<String>) {
        self.frame.lock().unwrap().draw(Some(status.into()));
    }
    /// Finish the spinner and clear the current line.
    pub fn stop(&self) {
        let mut frame = self.frame.lock().unwrap();
        if !frame.stopped {
            frame.stopped = true;
            self.task.abort();
            (frame.write)(CLEAR);
        }
    }
}
impl Drop for BuildVerificationSpinner {
    fn drop(&mut self) {
        self.stop();
    }
}

pub(super) struct Progress {
    pub io: Arc<dyn BuildVerificationCliIo>,
    pub spinner: Option<BuildVerificationSpinner>,
}
impl Progress {
    pub(super) fn new(io: Arc<dyn BuildVerificationCliIo>) -> Self {
        let spinner = io.raw_writer().map(BuildVerificationSpinner::new);
        Self { io, spinner }
    }
    pub(super) fn finish(&self) {
        if let Some(s) = &self.spinner {
            s.stop();
        }
    }
}
#[async_trait]
impl VerificationLogger for Progress {
    async fn log(&self, event: &VerificationLogEvent) -> Result<()> {
        match &self.spinner {
            Some(s) => s.update(format_build_verification_spinner_status(event)),
            None => self.io.stderr(&format_build_verification_progress(event)),
        }
        Ok(())
    }
}
