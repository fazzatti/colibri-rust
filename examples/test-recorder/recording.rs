//! Collect the same evidence regardless of the selected output.
use stellar_colibri_testkit::recorder::*;

/// Each test creates a recorder. The parent process supplies a shared run ID
/// and directory to aggregate their independent journals.
pub fn recorder() -> stellar_colibri::Result<TestRecorder> {
    TestRecorder::from_env(RecorderOptions {
        capture: CaptureLevel::Trace,
        events: Detail::Full,
        authorization: AuthorizationOptions {
            level: Detail::Full,
            signatures: false,
        },
        profiling: ProfilingOptions {
            timings: true,
            resources: true,
            fees: true,
        },
        ..Default::default()
    })
}

/// Start a fresh evidence directory per run. The CLI will reserve it atomically.
pub fn output_directory() -> String {
    let id = hex::encode(&stellar_colibri::generate_random_salt()[..8]);
    format!("{}/.local/colibri/{id}", env!("CARGO_MANIFEST_DIR"))
}
