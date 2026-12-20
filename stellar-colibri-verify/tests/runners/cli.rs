#![cfg(unix)]
use super::*;
#[path = "../../../stellar-colibri-testkit/tests/support/cli_fixture.rs"]
mod cli_fixture;
use tempfile::TempDir;
fn command(tmp: &TempDir, script: &str) -> DockerCommand {
    DockerCommand::default().with_program(cli_fixture::script(tmp, script))
}

#[tokio::test]
async fn direct_cli_can_execute_commands() {
    let tmp = tempdir().unwrap();
    let docker = command(&tmp, "echo \"$1 $2\"");
    assert_eq!(docker.execute(&["one", "two"]).await.unwrap(), "one two");
}

#[tokio::test]
async fn direct_cli_reports_missing_executable() {
    let tmp = tempdir().unwrap();
    let docker = DockerCommand::default().with_program(tmp.path().join("absent"));
    let err = docker.start(&id(), 20).await.err().unwrap();
    assert!(err.is(BLDV_037));
}

#[tokio::test]
async fn observes_created_then_running_then_terminal_state_and_bounded_both_streams() {
    let tmp = tempdir().unwrap();
    let docker = command(
        &tmp,
        r#"
if [ "$1" = start ]; then
  printf 'compiler'
  printf 'warnings' >&2
elif [ "$4" = '{{.State.Status}}' ]; then
  if [ -f "$0.mark" ]; then echo running; else touch "$0.mark"; echo created; fi
else
  echo exited:0
fi
"#,
    );
    let exit = docker.start(&id(), 4).await.unwrap().await.unwrap();
    assert_eq!(exit.status, 0);
    assert_eq!(exit.logs.stdout, "comp\n[logs truncated by Colibri]");
    assert_eq!(exit.logs.stderr, "warn\n[logs truncated by Colibri]");
}

#[tokio::test]
async fn short_lived_command_reports_daemon_status_even_if_cli_disagrees() {
    let tmp = tempdir().unwrap();
    let docker = command(
        &tmp,
        r#"
if [ "$1" = start ]; then printf 'failed' >&2; exit 1; fi
if [ "$4" = '{{.State.Status}}' ]; then echo exited; else echo exited:13; fi
"#,
    );
    let exit = docker.start(&id(), 20).await.unwrap().await.unwrap();
    assert_eq!(exit.status, 13);
    assert_eq!(exit.logs.stderr, "failed");
}

#[tokio::test]
async fn missing_attachment_after_success_is_not_a_verified_execution() {
    let tmp = tempdir().unwrap();
    let docker = command(
        &tmp,
        r#"
if [ "$1" = start ]; then exit 1; fi
if [ "$4" = '{{.State.Status}}' ]; then echo exited; else echo exited:0; fi
"#,
    );
    assert!(
        docker
            .start(&id(), 20)
            .await
            .unwrap()
            .await
            .unwrap_err()
            .is(BLDV_040)
    );
}

#[tokio::test]
async fn failed_start_is_distinct_from_later_exit() {
    let tmp = tempdir().unwrap();
    let docker = command(&tmp, "echo dead");
    let error = docker.start(&id(), 10).await.err().unwrap();
    assert!(error.is(BLDV_037));
}

#[tokio::test]
async fn failed_state_read_aborts_start() {
    let tmp = tempdir().unwrap();
    let docker = command(&tmp, "exit 1");
    assert!(docker.start(&id(), 10).await.is_err());
}
#[tokio::test(start_paused = true)]
async fn daemon_start_cannot_consume_unlimited_time() {
    let tmp = tempdir().unwrap();
    let docker = command(&tmp, "exec sleep 1");
    let error = docker.start(&id(), 10).await.err().unwrap();
    assert!(error.is(BLDV_037));
}

#[tokio::test]
async fn final_state_read_failure_is_reported() {
    let tmp = tempdir().unwrap();
    let docker = command(
        &tmp,
        r#"
if [ "$1" = start ]; then exit 0; fi
if [ "$4" = '{{.State.Status}}' ]; then echo running; else exit 1; fi
"#,
    );
    assert!(docker.start(&id(), 10).await.unwrap().await.is_err());
}

#[tokio::test]
async fn final_state_requires_exit_code() {
    let tmp = tempdir().unwrap();
    let docker = command(&tmp, "echo running");
    assert!(
        docker
            .start(&id(), 10)
            .await
            .unwrap()
            .await
            .unwrap_err()
            .is(BLDV_038)
    );
}

#[tokio::test]
async fn malformed_exit_code() {
    let tmp = tempdir().unwrap();
    let docker = command(
        &tmp,
        r#"
if [ "$1" = start ]; then exit 0; fi
if [ "$4" = '{{.State.Status}}' ]; then echo running; else echo exited:invalid; fi
"#,
    );
    assert!(
        docker
            .start(&id(), 10)
            .await
            .unwrap()
            .await
            .unwrap_err()
            .is(BLDV_038)
    );
}
