use super::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};

fn command() -> Command {
    let mut command = Command::new("/bin/sleep");
    command.arg("30").env_clear();
    command
}

fn descendant_command(ready: &std::path::Path, marker: &std::path::Path) -> Command {
    let mut command = Command::new("/bin/sh");
    command
        .args([
            "-c",
            "(/bin/sleep 1; /usr/bin/touch \"$2\") & printf '%s' \"$!\" > \"$1\"; wait",
            "fixture",
        ])
        .arg(ready)
        .arg(marker)
        .env_clear();
    command
}

fn supervision() -> Supervision {
    Supervision::new(Instant::now() + Duration::from_secs(3), 1024, 1024)
        .with_resources(crate::ResourceLimits::new().with_core_dump(crate::CoreDumpLimit::DISABLED))
        .with_group_rss(
            crate::GroupRssLimit::new(
                std::num::NonZeroU64::new(u32::MAX as u64).unwrap(),
                Duration::from_millis(10),
            )
            .unwrap(),
        )
}

fn assert_cleaned(pid: libc::pid_t) {
    assert!(pid > 0);
    let mut status = 0;
    // The library, rather than the test, must already have reaped the direct child.
    assert_eq!(
        unsafe { libc::waitpid(pid, &mut status, libc::WNOHANG) },
        -1
    );
    assert_eq!(
        std::io::Error::last_os_error().raw_os_error(),
        Some(libc::ECHILD)
    );
    // Descendants are not our waitable children; allow the kernel/adopting parent to finish
    // their asynchronous exit/reaping after SIGKILL, while checking that the group vanishes.
    let until = Instant::now() + Duration::from_secs(2);
    while Instant::now() < until {
        if unsafe { libc::killpg(pid, 0) } < 0
            && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(unsafe { libc::killpg(pid, 0) }, -1);
    assert_eq!(
        std::io::Error::last_os_error().raw_os_error(),
        Some(libc::ESRCH)
    );
}

fn fd_count() -> i32 {
    unsafe {
        libc::proc_pidinfo(
            libc::getpid(),
            libc::PROC_PIDLISTFDS,
            0,
            std::ptr::null_mut(),
            0,
        )
    }
}

#[test]
fn setup_registration_monitor_and_io_failure_reap_and_close_every_owned_pipe() {
    for stage in [Stage::Setup, Stage::Registration, Stage::Monitor, Stage::Io] {
        let fixture = tempfile::tempdir().unwrap();
        let ready = fixture.path().join("ready");
        let marker = fixture.path().join("late-effect");
        let pid = Arc::new(AtomicI32::new(0));
        let before = fd_count();
        let started = Instant::now();
        let result = execute(
            descendant_command(&ready, &marker),
            &[],
            supervision(),
            Cancellation::new(),
            Hooks {
                fault: Some(stage),
                pid: Some(pid.clone()),
                cancel: None,
                ready: Some(ready),
            },
        );
        assert!(match stage {
            Stage::Setup | Stage::Registration => matches!(result, Err(SupervisedError::Setup(_))),
            Stage::Monitor => matches!(result, Err(SupervisedError::MonitorFailed(_))),
            Stage::Io => matches!(result, Err(SupervisedError::Io(_))),
            Stage::Unwind => unreachable!(),
        });
        assert!(
            started.elapsed() < Duration::from_millis(900),
            "injected failure waited for the fixture's late effect: {:?}",
            started.elapsed()
        );
        assert_cleaned(pid.load(Ordering::Acquire));
        assert_eq!(fd_count(), before, "an owned pipe survived the failed run");
        std::thread::sleep(Duration::from_millis(1100));
        assert!(!marker.exists(), "a descendant survived injected {stage:?}");
    }
}

#[test]
fn worker_unwind_drops_the_group_guard_and_pipes() {
    let pid = Arc::new(AtomicI32::new(0));
    let captured = pid.clone();
    let before = fd_count();
    let worker = std::thread::spawn(move || {
        execute(
            command(),
            &[],
            supervision(),
            Cancellation::new(),
            Hooks {
                fault: Some(Stage::Unwind),
                pid: Some(captured),
                cancel: None,
                ready: None,
            },
        )
    });
    assert!(matches!(
        worker.join().unwrap(),
        Err(SupervisedError::WorkerPanicked)
    ));
    assert_cleaned(pid.load(Ordering::Acquire));
    assert_eq!(fd_count(), before);
}

#[test]
fn dropping_an_owned_live_child_terminates_and_reaps_it() {
    let mut command = command();
    platform::prepare(&mut command, crate::ResourceLimits::new()).unwrap();
    #[expect(
        clippy::disallowed_methods,
        reason = "exercise the process owner's drop guard directly"
    )]
    let owner = Owner::new(command.spawn().unwrap());
    let pid = owner.pid();
    drop(owner);
    assert_cleaned(pid);
}

#[test]
fn cancellation_during_setup_reaps_the_already_started_child() {
    for stage in [Stage::Setup, Stage::Registration] {
        let pid = Arc::new(AtomicI32::new(0));
        let cancellation = Cancellation::new();
        let result = execute(
            command(),
            &[],
            supervision(),
            cancellation.clone(),
            Hooks {
                fault: None,
                pid: Some(pid.clone()),
                cancel: Some((stage, cancellation)),
                ready: None,
            },
        );
        assert!(matches!(result, Err(SupervisedError::Cancelled)));
        assert_cleaned(pid.load(Ordering::Acquire));
    }
}

#[test]
fn synthetic_background_fixture_remains_in_the_owned_group() {
    let fixture = tempfile::tempdir().unwrap();
    let ready = fixture.path().join("ready");
    let marker = fixture.path().join("late-effect");
    let mut command = descendant_command(&ready, &marker);
    command.stdout(Stdio::null()).stderr(Stdio::null());
    platform::prepare(&mut command, crate::ResourceLimits::new()).unwrap();
    #[expect(
        clippy::disallowed_methods,
        reason = "exercise this owner's synthetic group fixture"
    )]
    let mut owner = Owner::new(command.spawn().unwrap());
    let until = Instant::now() + Duration::from_secs(2);
    let child_pid = loop {
        if let Ok(text) = std::fs::read_to_string(&ready) {
            if let Ok(pid) = text.parse::<libc::pid_t>() {
                break pid;
            }
        }
        assert!(Instant::now() < until, "fixture readiness not reached");
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(
        unsafe { libc::getpgid(child_pid) },
        owner.pid(),
        "fixture left the supervised group"
    );
    owner.finish().unwrap();
    std::thread::sleep(Duration::from_millis(1100));
    assert!(!marker.exists());
}
