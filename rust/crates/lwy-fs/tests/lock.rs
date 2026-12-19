//! `lwy_fs::lock`: exclusion between holders, the wait policies, and directory locks. The crash
//! case (a killed holder) is `tests/lock_crash.rs`.

use lwy_fs::lock::{FileLock, LockError, Mode, Wait};
use std::time::Duration;

fn contended(outcome: Result<FileLock, LockError>) -> bool {
    matches!(outcome, Err(LockError::Contended))
}

#[test]
fn an_exclusive_lock_excludes_every_other_holder_until_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("doc.lock");
    let held = FileLock::open(&path, Mode::Exclusive, Wait::Never).unwrap();
    assert!(contended(FileLock::open(
        &path,
        Mode::Exclusive,
        Wait::Never
    )));
    assert!(contended(FileLock::open(&path, Mode::Shared, Wait::Never)));
    drop(held);
    FileLock::open(&path, Mode::Exclusive, Wait::Never).unwrap();
}

#[test]
fn shared_holders_coexist_and_keep_a_writer_out() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("doc.lock");
    let first = FileLock::open(&path, Mode::Shared, Wait::Never).unwrap();
    let second = FileLock::open(&path, Mode::Shared, Wait::Never).unwrap();
    assert!(contended(FileLock::open(
        &path,
        Mode::Exclusive,
        Wait::Never
    )));
    drop((first, second));
    FileLock::open(&path, Mode::Exclusive, Wait::Never).unwrap();
}

#[test]
fn a_timeout_gives_up_on_a_held_lock_and_takes_one_released_in_time() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("doc.lock");
    let held = FileLock::open(&path, Mode::Exclusive, Wait::Never).unwrap();
    let short = Wait::Timeout(Duration::from_millis(30));
    assert!(contended(FileLock::open(&path, Mode::Exclusive, short)));

    let release = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        drop(held);
    });
    let long = Wait::Timeout(Duration::from_secs(20));
    FileLock::open(&path, Mode::Exclusive, long).unwrap();
    release.join().unwrap();
}

#[test]
fn a_blocking_lock_waits_for_the_holder() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("doc.lock");
    let held = FileLock::open(&path, Mode::Exclusive, Wait::Never).unwrap();
    let waiter_path = path.clone();
    let waiter = std::thread::spawn(move || {
        FileLock::open(&waiter_path, Mode::Exclusive, Wait::Forever).map(drop)
    });
    std::thread::sleep(Duration::from_millis(30));
    assert!(!waiter.is_finished(), "the waiter must block while held");
    drop(held);
    waiter.join().unwrap().unwrap();
}

#[cfg(unix)]
#[test]
fn a_directory_lock_creates_nothing_and_survives_a_rename_inside() {
    let dir = tempfile::tempdir().unwrap();
    let docs = dir.path().join("docs");
    std::fs::create_dir(&docs).unwrap();
    let held = FileLock::directory(&docs, Mode::Exclusive, Wait::Never).unwrap();
    lwy_fs::atomic_write_str(&docs.join("process.toml"), "size = \"lite\"\n", None).unwrap();
    assert!(contended(FileLock::directory(
        &docs,
        Mode::Exclusive,
        Wait::Never
    )));
    drop(held);
    let names: Vec<_> = std::fs::read_dir(&docs)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(names, ["process.toml"]);
}
