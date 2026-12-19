#![cfg(target_os = "macos")]

mod fixture;

use lwy_proc::{
    Cancellation, CoreDumpLimit, CpuLimit, DescriptorLimit, GroupRssLimit, ResourceLimits, Stream,
    SupervisedError, Supervision, run_supervised,
};
use std::io::Write;
use std::num::NonZeroU64;
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::process::ExitStatusExt;
use std::process::Command;
use std::time::{Duration, Instant};

fn number(value: u64) -> NonZeroU64 {
    NonZeroU64::new(value).unwrap()
}

fn command(mode: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args(["--ignored", "--exact", "fixture::child", "--nocapture"])
        .env_clear()
        .env("LWY_PROC_FIXTURE", mode);
    command
}

fn supervision() -> Supervision {
    Supervision::new(
        Instant::now() + Duration::from_secs(5),
        1024 * 1024,
        1024 * 1024,
    )
    .with_resources(ResourceLimits::new().with_core_dump(CoreDumpLimit::DISABLED))
}

#[test]
fn independent_caps_reject_either_overflow_without_returning_a_prefix() {
    for (mode, stream) in [("stdout", Stream::Stdout), ("stderr", Stream::Stderr)] {
        let settings = Supervision::new(Instant::now() + Duration::from_secs(5), 1024, 8192);
        let result = run_supervised(command(mode), &[], settings, Cancellation::new());
        let expected = if stream == Stream::Stdout { 1024 } else { 8192 };
        assert!(
            matches!(result, Err(SupervisedError::OutputExceeded { stream: actual, limit }) if actual == stream && limit == expected)
        );
    }
}

#[test]
fn feeds_and_drains_both_streams_without_blocking_and_keeps_nonzero_status() {
    let input = vec![b'x'; 256 * 1024];
    let output =
        run_supervised(command("echo"), &input, supervision(), Cancellation::new()).unwrap();
    assert!(output.status.success());
    assert!(output.stdout.windows(input.len()).any(|part| part == input));
    assert!(output.stderr.iter().all(|byte| *byte == b'e'));
    assert!(!output.stderr.is_empty());
    let output =
        run_supervised(command("failure"), &[], supervision(), Cancellation::new()).unwrap();
    assert!(!output.status.success());
}

#[test]
fn cancellation_is_one_shot_shared_and_checked_before_spawn() {
    let cancellation = Cancellation::new();
    drop(cancellation.clone());
    assert!(!cancellation.is_cancelled());
    cancellation.cancel();
    cancellation.cancel();
    let result = run_supervised(
        Command::new("/nonexistent/synthetic-program"),
        &[],
        supervision(),
        cancellation.clone(),
    );
    assert!(matches!(result, Err(SupervisedError::Cancelled)));
    assert!(cancellation.is_cancelled());
}

#[test]
fn one_absolute_deadline_is_not_restarted_for_the_second_invocation() {
    let deadline = Instant::now() + Duration::from_millis(100);
    let settings = Supervision::new(deadline, 1024, 1024);
    assert!(matches!(
        run_supervised(command("sleep"), &[], settings, Cancellation::new()),
        Err(SupervisedError::DeadlineExceeded)
    ));
    assert!(matches!(
        run_supervised(
            Command::new("/nonexistent/synthetic-program"),
            &[],
            settings,
            Cancellation::new()
        ),
        Err(SupervisedError::DeadlineExceeded)
    ));
}

#[test]
fn inherited_descriptor_is_excluded_even_above_the_new_child_limit() {
    let mut file = tempfile::tempfile().unwrap();
    file.write_all(b"synthetic descriptor sentinel").unwrap();
    let fd = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_DUPFD, 300) };
    assert!(fd >= 300);
    let _sentinel = unsafe { std::fs::File::from_raw_fd(fd) };
    let mut child = command("descriptor");
    child.env("LWY_PROC_FD", fd.to_string());
    let settings = supervision().with_resources(
        ResourceLimits::new()
            .with_open_files(DescriptorLimit::new(number(64)))
            .with_core_dump(CoreDumpLimit::DISABLED),
    );
    let output = run_supervised(child, &[], settings, Cancellation::new()).unwrap();
    assert!(
        output.status.success(),
        "the inherited descriptor reached the executable"
    );
}

#[test]
fn cpu_fd_and_core_limits_are_applied_in_the_executable() {
    let resources = ResourceLimits::new()
        .with_cpu(CpuLimit::seconds(number(1), number(2)).unwrap())
        .with_open_files(DescriptorLimit::new(number(64)))
        .with_core_dump(CoreDumpLimit::DISABLED);
    let output = run_supervised(
        command("limits"),
        &[],
        supervision().with_resources(resources),
        Cancellation::new(),
    )
    .unwrap();
    assert!(
        output.status.success(),
        "the child did not observe the requested limits"
    );
    let output = run_supervised(
        command("cpu"),
        &[],
        supervision().with_resources(resources),
        Cancellation::new(),
    )
    .unwrap();
    assert!(matches!(
        output.status.signal(),
        Some(libc::SIGXCPU | libc::SIGKILL)
    ));
}

#[test]
fn rss_kill_is_a_sampled_threshold_and_churn_does_not_require_process_content() {
    let limit = GroupRssLimit::new(number(32 * 1024 * 1024), Duration::from_millis(10)).unwrap();
    let result = run_supervised(
        command("memory"),
        &[],
        supervision().with_group_rss(limit),
        Cancellation::new(),
    );
    assert!(
        matches!(result, Err(SupervisedError::GroupRssExceeded { limit_bytes, observed_bytes }) if observed_bytes > limit_bytes),
        "unexpected error category: {:?}",
        result.as_ref().err()
    );
    let generous = GroupRssLimit::new(number(512 * 1024 * 1024), Duration::from_millis(1)).unwrap();
    let output = run_supervised(
        command("churn"),
        &[],
        supervision().with_group_rss(generous),
        Cancellation::new(),
    )
    .unwrap();
    assert!(output.status.success());
}

#[test]
fn normal_leader_exit_terminates_descendants_even_after_they_close_all_pipes() {
    let fixture = tempfile::tempdir().unwrap();
    let marker = fixture.path().join("late-effect");
    let mut child = command("descendant-exit");
    child.env("LWY_PROC_MARKER", &marker);
    let output = run_supervised(child, &[], supervision(), Cancellation::new()).unwrap();
    assert!(output.status.success());
    std::thread::sleep(Duration::from_millis(600));
    assert!(!marker.exists(), "a descendant survived normal completion");
}

#[test]
fn cancellation_terminates_descendants_and_closes_inherited_pipes() {
    let fixture = tempfile::tempdir().unwrap();
    let marker = fixture.path().join("late-effect");
    let ready = fixture.path().join("ready");
    let mut child = command("descendant-wait");
    child
        .env("LWY_PROC_MARKER", &marker)
        .env("LWY_PROC_READY", &ready);
    let cancellation = Cancellation::new();
    let trigger = cancellation.clone();
    std::thread::scope(|scope| {
        let worker = scope.spawn(move || run_supervised(child, &[], supervision(), cancellation));
        let until = Instant::now() + Duration::from_secs(3);
        while !ready.exists() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(ready.exists(), "synthetic descendant was not started");
        trigger.cancel();
        assert!(matches!(
            worker.join().unwrap(),
            Err(SupervisedError::Cancelled)
        ));
    });
    std::thread::sleep(Duration::from_millis(600));
    assert!(!marker.exists());
}

#[test]
fn deadline_terminates_the_new_runners_descendants_without_late_effects() {
    let fixture = tempfile::tempdir().unwrap();
    let marker = fixture.path().join("late-effect");
    let ready = fixture.path().join("ready");
    let mut child = command("descendant-wait");
    child
        .env("LWY_PROC_MARKER", &marker)
        .env("LWY_PROC_READY", &ready);
    let settings = Supervision::new(Instant::now() + Duration::from_millis(300), 1024, 1024);
    assert!(matches!(
        run_supervised(child, &[], settings, Cancellation::new()),
        Err(SupervisedError::DeadlineExceeded)
    ));
    assert!(
        ready.exists(),
        "the deadline case did not reach its descendant fixture"
    );
    std::thread::sleep(Duration::from_millis(600));
    assert!(!marker.exists());
}

#[test]
fn malformed_or_unapplicable_resource_requests_fail_before_execution() {
    assert!(CpuLimit::seconds(number(2), number(1)).is_err());
    assert!(GroupRssLimit::new(number(1), Duration::ZERO).is_err());
    let resources = ResourceLimits::new().with_core_dump(CoreDumpLimit::bytes(u64::MAX));
    let result = run_supervised(
        Command::new("/nonexistent/synthetic-program"),
        &[],
        supervision().with_resources(resources),
        Cancellation::new(),
    );
    assert!(matches!(result, Err(SupervisedError::InvalidOptions)));
}

#[test]
fn rss_threshold_includes_descendant_resident_memory() {
    let limit = GroupRssLimit::new(number(32 * 1024 * 1024), Duration::from_millis(10)).unwrap();
    let result = run_supervised(
        command("memory-descendants"),
        &[],
        supervision().with_group_rss(limit),
        Cancellation::new(),
    );
    assert!(
        matches!(result, Err(SupervisedError::GroupRssExceeded { limit_bytes, observed_bytes }) if observed_bytes > limit_bytes)
    );
}

#[test]
fn fixed_error_display_never_formats_command_or_underlying_io_text() {
    let sensitive = "synthetic-command-output-sentinel";
    let error = SupervisedError::MonitorFailed(std::io::Error::other(sensitive));
    assert!(!error.to_string().contains(sensitive));
    let error = SupervisedError::CleanupFailed {
        cause: Some(Box::new(error)),
        source: std::io::Error::other(sensitive),
    };
    assert!(!error.to_string().contains(sensitive));
}

#[test]
fn zero_caps_accept_empty_streams_and_reject_the_first_byte() {
    let settings = Supervision::new(Instant::now() + Duration::from_secs(2), 0, 0);
    let output = run_supervised(
        Command::new("/usr/bin/true"),
        &[],
        settings,
        Cancellation::new(),
    )
    .unwrap();
    assert!(output.status.success());
    // Exercise the short-exit race between overflow, WNOWAIT observation and killpg.
    for _ in 0..16 {
        let mut command = Command::new("/usr/bin/printf");
        command.arg("x");
        let result = run_supervised(
            command,
            &[],
            Supervision::new(Instant::now() + Duration::from_secs(2), 0, 0),
            Cancellation::new(),
        );
        assert!(
            matches!(
                result,
                Err(SupervisedError::OutputExceeded {
                    stream: Stream::Stdout,
                    limit: 0
                })
            ),
            "unexpected error category: {:?}",
            result.as_ref().err()
        );
    }
}
