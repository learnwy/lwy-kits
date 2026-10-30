//! Concurrent writers of one path: each `atomic_write` renames its own complete temp file, so
//! every write succeeds and the target is always exactly one writer's whole version.

use std::path::Path;
use std::sync::{Arc, Barrier};

const WRITERS: usize = 8;
const ROUNDS: usize = 25;

/// A version large enough that a torn write or a shared temp file would show as a mixed body.
fn version(writer: usize, round: usize) -> String {
    format!("writer={writer} round={round}\n").repeat(512)
}

fn is_whole_version(body: &str) -> bool {
    let Some(first) = body.lines().next() else {
        return false;
    };
    body == format!("{first}\n").repeat(512)
}

fn temp_files(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".lwytmp"))
        .collect()
}

#[test]
fn concurrent_writers_of_one_path_all_succeed_and_leave_one_whole_version() {
    let dir = tempfile::tempdir().unwrap();
    let path = Arc::new(dir.path().join("record.toml"));
    let start = Arc::new(Barrier::new(WRITERS));
    let handles: Vec<_> = (0..WRITERS)
        .map(|writer| {
            let path = Arc::clone(&path);
            let start = Arc::clone(&start);
            std::thread::spawn(move || {
                start.wait();
                for round in 0..ROUNDS {
                    lwy_fs::atomic_write_str(&path, &version(writer, round), None)
                        .expect("every concurrent write renames its own temp file");
                    let seen = std::fs::read_to_string(&*path).unwrap();
                    assert!(is_whole_version(&seen), "a reader never sees a torn file");
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }

    let last = std::fs::read_to_string(&*path).unwrap();
    assert!(
        is_whole_version(&last),
        "the final file is one complete version"
    );
    assert!(
        (0..WRITERS).any(|w| last == version(w, ROUNDS - 1)),
        "the final file is some writer's last version"
    );
    assert!(
        temp_files(dir.path()).is_empty(),
        "no temp file is left behind"
    );
}

#[test]
fn a_whole_version_check_rejects_a_mixed_body() {
    // Control for the check above: two writers' bodies spliced together are not a version.
    let half = version(0, 0).len() / 2;
    let mixed = format!("{}{}", &version(0, 0)[..half], &version(1, 0)[half..]);
    assert!(!is_whole_version(&mixed));
    assert!(is_whole_version(&version(1, 0)));
}
