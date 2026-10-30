//! `lwy_fs::lock`: the kernel releases a lock whose holder process was killed.
//!
//! This is its own test binary: a fork inherits every open lock handle until its exec closes
//! them, so a spawn running beside the in-process lock tests could briefly hold their locks.

use lwy_fs::lock::{FileLock, LockError, Mode, Wait};
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

/// Carries the lock path to the child holder (this test binary run again for one test).
const HOLDER_PATH_ENV: &str = "LWY_FS_TEST_LOCK_HOLDER_PATH";
const READY: &str = "lwy-fs-lock-held";

#[test]
fn a_killed_holder_releases_its_lock() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("doc.lock");
    let mut holder = spawn_holder(&path);
    let probe = FileLock::open(&path, Mode::Exclusive, Wait::Never);
    assert!(matches!(probe, Err(LockError::Contended)));
    // SIGKILL, like a crash: no destructor or cleanup runs in the holder.
    holder.kill().unwrap();
    holder.wait().unwrap();
    let wait = Wait::Timeout(Duration::from_secs(20));
    FileLock::open(&path, Mode::Exclusive, wait).unwrap();
}

/// The child's body: in an ordinary run it returns at once; as the holder it locks the file,
/// reports [`READY`], and blocks until killed or until its stdin closes.
#[test]
fn lock_holder_child() {
    #[expect(
        clippy::disallowed_methods,
        reason = "the child fixture receives its lock path from the parent test's environment"
    )]
    let Some(path) = std::env::var_os(HOLDER_PATH_ENV) else {
        return;
    };
    let lock = FileLock::open(path.as_ref(), Mode::Exclusive, Wait::Never).unwrap();
    let mut stdout = std::io::stdout();
    writeln!(stdout, "{READY}").unwrap();
    stdout.flush().unwrap();
    let _ = std::io::stdin().read_to_end(&mut Vec::new());
    drop(lock);
}

fn spawn_holder(path: &std::path::Path) -> Child {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "--exact",
            "lock_holder_child",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(HOLDER_PATH_ENV, path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[expect(
        clippy::disallowed_methods,
        reason = "the test needs a live child holding a lock; it kills and reaps it"
    )]
    let mut child = command.spawn().unwrap();
    let stdout = child.stdout.take().unwrap();
    let (ready_tx, ready_rx) = mpsc::channel();
    std::thread::spawn(move || {
        // libtest prints `test <name> ... ` without a newline first, so the marker can share it.
        let mut lines = BufReader::new(stdout).lines();
        if lines.any(|line| line.is_ok_and(|l| l.trim_end().ends_with(READY))) {
            let _ = ready_tx.send(());
        }
    });
    if ready_rx.recv_timeout(Duration::from_secs(20)).is_err() {
        let _ = child.kill();
        let _ = child.wait();
        panic!("the lock holder did not report the lock held in time");
    }
    child
}
