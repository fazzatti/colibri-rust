use super::*;
const CLEAR: &str = "\r\x1b[2K";
const LOCAL: &[&str] = &["--wasm", "local.wasm"];

#[tokio::test]
async fn interactive_progress_uses_spinner() {
    let io = Io::interactive();
    let status =
        run_build_verification_cli_with(&args(LOCAL), io.clone(), &Backend::default()).await;
    assert_eq!(status, Exit::Verified);
    let lines = io.err.lock().unwrap();
    assert!(lines[0].ends_with("Verifying contract build…"));
    assert!(lines[1].ends_with("Rebuilding contract…"));
    assert_eq!(lines[2], CLEAR);
    assert_eq!(io.output(), "VERIFIED");
}

#[tokio::test]
async fn json_keeps_stderr_free_of_progress() {
    let io = Io::interactive();
    let status = run_build_verification_cli_with(
        &args(&["--json", "--wasm", "local.wasm"]),
        io.clone(),
        &Backend::default(),
    )
    .await;
    assert_eq!(status, Exit::Verified);
    assert!(io.errors().is_empty());
}

#[tokio::test]
async fn explicit_quiet_suppresses_the_spinner_only() {
    let io = Io::interactive();
    let status = run_build_verification_cli_with(
        &args(&["--quiet", "--wasm", "local.wasm"]),
        io.clone(),
        &Backend::default(),
    )
    .await;
    assert_eq!(status, Exit::Verified);
    assert!(io.errors().is_empty());
    assert_eq!(io.output(), "VERIFIED");
}

#[tokio::test]
async fn redirected_output_has_no_ansi_progress() {
    let io = Io::standard();
    let status =
        run_build_verification_cli_with(&args(LOCAL), io.clone(), &Backend::default()).await;
    assert_eq!(status, Exit::Verified);
    assert!(io.errors().is_empty());
}

#[tokio::test]
async fn interactive_writer_with_lines_only() {
    let io = Arc::new(Io {
        interactive: true,
        ..Default::default()
    });
    let exit = run_build_verification_cli_with(&args(LOCAL), io.clone(), &Backend::default()).await;
    assert_eq!(exit, Exit::Verified);
    assert_eq!(io.errors(), "INFO execute-contract-build WORK working");
}

#[tokio::test]
async fn line_is_cleared_before_error_output() {
    let io = Io::interactive();
    let deps = Backend {
        verify: Fail::Error(BLDV_003),
        ..Default::default()
    };
    let code = run_build_verification_cli_with(&args(LOCAL), io.clone(), &deps).await;
    assert_eq!(code, Exit::Failed);
    let lines = io.err.lock().unwrap();
    assert_eq!(lines[2], CLEAR);
    assert!(lines[3].starts_with("ERROR BLDV_003"));
}

#[tokio::test]
async fn initialization_errors_also_clear_the_line() {
    let io = Io::interactive();
    let deps = Backend {
        init: Fail::Error(GEN_000),
        ..Default::default()
    };
    let code = run_build_verification_cli_with(&args(LOCAL), io.clone(), &deps).await;
    assert_eq!(code, Exit::Failed);
    let lines = io.err.lock().unwrap();
    assert_eq!(lines[1], CLEAR);
    assert!(lines[2].starts_with("ERROR BLDV_131"));
}

#[tokio::test]
async fn dropping_the_spinner_releases_its_timer_and_writer() {
    let io = Io::interactive();
    let spinner = BuildVerificationSpinner::new(io.raw_writer().unwrap());
    tokio::task::yield_now().await;
    drop(spinner);
    tokio::task::yield_now().await;
    assert_eq!(Arc::strong_count(&io.err), 1);
    assert_eq!(io.err.lock().unwrap().last().unwrap(), CLEAR);
}
#[tokio::test(start_paused = true)]
async fn animated_frames_update_and_stop_exactly_once() {
    let io = Io::interactive();
    let spinner = BuildVerificationSpinner::new(io.raw_writer().unwrap());
    tokio::task::yield_now().await;
    tokio::time::advance(std::time::Duration::from_millis(80)).await;
    tokio::task::yield_now().await;
    spinner.update("building");
    spinner.stop();
    spinner.stop();
    spinner.update("after stop");
    tokio::time::advance(std::time::Duration::from_millis(200)).await;
    tokio::task::yield_now().await;
    assert_eq!(
        *io.err.lock().unwrap(),
        [
            format!("{CLEAR}⠋ Verifying contract build…"),
            format!("{CLEAR}⠙ Verifying contract build…"),
            format!("{CLEAR}⠹ building"),
            CLEAR.into()
        ]
    );
}
