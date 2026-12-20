//! Helpers for isolated Docker CLI fixtures on Unix.
use std::{path::PathBuf, process::Command};

pub fn script(directory: &tempfile::TempDir, body: &str) -> PathBuf {
    let path = directory.path().join("docker");
    // Only the child opens the executable for writing. On Linux, a concurrent
    // fork in a sibling test can otherwise inherit the open writer until exec
    // and make starting a freshly written script fail with ETXTBSY.
    let result = Command::new("/bin/sh")
        .args([
            "-c",
            r#"umask 077 && printf '%s\n' '#!/bin/sh' "$2" > "$1" && chmod 700 "$1""#,
            "fixture",
        ])
        .arg(&path)
        .arg(body)
        .status()
        .unwrap();
    assert!(result.success());
    path
}
