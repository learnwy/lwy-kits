#![cfg(unix)]

use lwy_process::{ProcessError, run_bounded};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn shell(script: &str) -> Command {
    let mut command = Command::new("/bin/sh");
    command.arg("-c").arg(script).stderr(Stdio::piped());
    command
}

#[test]
fn drains_both_pipes_before_the_child_consumes_large_input() {
    let input = vec![b'x'; 512 * 1024];
    let output = run_bounded(
        shell("head -c 524288 /dev/zero; head -c 524288 /dev/zero >&2; cat"),
        &input,
        Duration::from_secs(10),
    )
    .unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout.len(), 1024 * 1024);
    assert_eq!(&output.stdout[512 * 1024..], input);
    assert_eq!(output.stderr, vec![0; 512 * 1024]);
}

#[test]
fn preserves_child_failure_and_diagnostics() {
    let output = run_bounded(
        shell("printf result; printf diagnostic >&2; exit 7"),
        &[],
        Duration::from_secs(2),
    )
    .unwrap();
    assert_eq!(output.status.code(), Some(7));
    assert_eq!(output.stdout, b"result");
    assert_eq!(output.stderr, b"diagnostic");
}

#[test]
fn timeout_closes_descendant_pipes_and_prevents_later_effects() {
    let fixture = tempfile::tempdir().unwrap();
    let marker = fixture.path().join("unexpected");
    let mut command = shell("(sleep 1; touch \"$1\") & wait");
    command.arg("fixture").arg(&marker);
    let start = Instant::now();
    assert!(matches!(
        run_bounded(command, &[], Duration::from_millis(100)),
        Err(ProcessError::TimedOut(_))
    ));
    assert!(start.elapsed() < Duration::from_secs(2));
    std::thread::sleep(Duration::from_millis(1100));
    assert!(!marker.exists(), "the timed-out descendant survived");
}

#[tokio::test]
async fn accepts_calls_from_an_existing_runtime() {
    let output = run_bounded(shell("printf ok"), &[], Duration::from_secs(2)).unwrap();
    assert_eq!(output.stdout, b"ok");
}
