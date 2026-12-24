use super::*;
use crate::{Event, EventSink, NdjsonSink};

#[test]
fn a_concurrent_change_is_its_own_error_without_product_wording() {
    // The host decides how to word it (lwy names its usage stream).
    assert_eq!(
        SnapshotError::Changed.to_string(),
        "stream changed during the shared-lock read"
    );
}

#[test]
fn missing_directory_or_file_is_none() {
    let temporary = tempfile::tempdir().unwrap();
    let missing_dir = temporary.path().join("absent").join("events.ndjson");
    assert!(read_locked_snapshot(&missing_dir, 1024).unwrap().is_none());
    let missing_file = temporary.path().join("events.ndjson");
    assert!(read_locked_snapshot(&missing_file, 1024).unwrap().is_none());
}

#[test]
fn reads_what_the_sink_wrote_and_enforces_the_budget() {
    let temporary = tempfile::tempdir().unwrap();
    let path = temporary.path().join("events.ndjson");
    let sink = NdjsonSink::<String>::new(path.clone());
    sink.write(&Event {
        ts: "1".into(),
        source: "fixture".into(),
        event_type: "fixture.type".into(),
        name: None,
        data: None,
        private: false,
    })
    .unwrap();
    let bytes = read_locked_snapshot(&path, 1024).unwrap().unwrap();
    assert_eq!(bytes, std::fs::read(&path).unwrap());
    assert!(matches!(
        read_locked_snapshot(&path, 4),
        Err(SnapshotError::TooLarge { max_bytes: 4, .. })
    ));
}

#[cfg(unix)]
#[test]
fn symlinked_stream_is_refused() {
    let temporary = tempfile::tempdir().unwrap();
    let outside = temporary.path().join("outside");
    std::fs::write(&outside, b"owner data").unwrap();
    let path = temporary.path().join("events.ndjson");
    std::os::unix::fs::symlink(&outside, &path).unwrap();
    assert!(matches!(
        read_locked_snapshot(&path, 1024),
        Err(SnapshotError::UnsafePath(_))
    ));
}
