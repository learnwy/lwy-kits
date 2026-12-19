#![cfg(unix)]

use lwy_proc::{Limits, Overflow, ProcessError, Stream, run_bounded, run_limited};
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

#[test]
fn caps_each_stream_and_reports_what_was_dropped() {
    let outcome = run_limited(
        shell("head -c 100000 /dev/zero; printf abcdef >&2"),
        &[],
        Limits::new(Duration::from_secs(10)).with_max_output_bytes(4),
    )
    .unwrap();
    assert!(outcome.status.success(), "the child ran to completion");
    assert_eq!(outcome.stdout.bytes, vec![0; 4]);
    assert_eq!(outcome.stdout.dropped, 100_000 - 4);
    assert_eq!(outcome.stderr.bytes, b"abcd");
    assert_eq!(outcome.stderr.dropped, 2);
    assert!(outcome.is_truncated());
    assert!(matches!(
        outcome.into_complete_output(),
        Err(ProcessError::OutputExceeded {
            stream: Stream::Stdout,
            limit: 4,
            dropped: 99_996,
        })
    ));
}

#[test]
fn output_within_the_cap_is_complete() {
    let outcome = run_limited(
        shell("printf four"),
        &[],
        Limits::new(Duration::from_secs(2)).with_max_output_bytes(4),
    )
    .unwrap();
    assert!(!outcome.is_truncated());
    assert_eq!(outcome.into_complete_output().unwrap().stdout, b"four");
}

#[test]
fn terminate_on_overflow_ends_a_runaway_producer() {
    let start = Instant::now();
    let result = run_limited(
        shell("while :; do printf xxxxxxxx; done"),
        &[],
        Limits::new(Duration::from_secs(10))
            .with_max_output_bytes(1024)
            .with_overflow(Overflow::Terminate),
    );
    assert!(matches!(
        result,
        Err(ProcessError::OutputExceeded {
            stream: Stream::Stdout,
            limit: 1024,
            dropped,
        }) if dropped > 0
    ));
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "the producer was not ended"
    );
}

#[test]
fn termination_grace_sends_sigterm_before_sigkill() {
    let fixture = tempfile::tempdir().unwrap();
    let marker = fixture.path().join("terminated");
    let mut command = shell("trap 'touch \"$1\"; exit 0' TERM; while :; do sleep 0.05; done");
    command.arg("fixture").arg(&marker);
    let result = run_limited(
        command,
        &[],
        Limits::new(Duration::from_millis(200)).with_termination_grace(Duration::from_secs(2)),
    );
    assert!(
        matches!(result, Err(ProcessError::TimedOut(_))),
        "{result:?}"
    );
    assert!(marker.exists(), "the child never handled SIGTERM");
}

#[test]
fn a_missing_program_is_a_spawn_failure() {
    let result = run_bounded(
        Command::new("/nonexistent/lwy-proc-fixture"),
        &[],
        Duration::from_secs(2),
    );
    assert!(matches!(result, Err(ProcessError::Spawn(_))));
}

#[tokio::test]
async fn accepts_calls_from_an_existing_runtime() {
    let output = run_bounded(shell("printf ok"), &[], Duration::from_secs(2)).unwrap();
    assert_eq!(output.stdout, b"ok");
}
