use super::file::{event_lock_path, sibling_path};
use super::*;
use serde_json::json;

type TestSink = NdjsonSink<String>;

fn event(index: usize, payload_bytes: usize) -> Event<String> {
    Event {
        ts: index.to_string(),
        source: "fixture".to_string(),
        event_type: "test.retention".to_string(),
        name: Some(format!("event-{index}")),
        data: Some(json!({ "payload": "x".repeat(payload_bytes) })),
        private: false,
    }
}

#[test]
fn append_and_read_round_trip() {
    let temporary = tempfile::tempdir().unwrap();
    let path = temporary.path().join("events.ndjson");
    let sink = TestSink::new(path);
    for index in 0..5 {
        EventSink::write(&sink, &event(index, 4)).unwrap();
    }
    let events = EventSink::read(&sink, usize::MAX).unwrap();
    assert_eq!(events.len(), 5);
    assert_eq!(events.first().unwrap().name.as_deref(), Some("event-0"));
    assert_eq!(events.last().unwrap().name.as_deref(), Some("event-4"));
}

#[test]
fn read_missing_stream_is_empty() {
    let temporary = tempfile::tempdir().unwrap();
    let sink = TestSink::new(temporary.path().join("events.ndjson"));
    assert!(EventSink::read(&sink, 10).unwrap().is_empty());
}

#[test]
fn compaction_keeps_a_bounded_valid_recent_tail() {
    let temporary = tempfile::tempdir().unwrap();
    let path = temporary.path().join("events.ndjson");
    let max_bytes = 1_024;
    let sink = TestSink::with_max_bytes(path.clone(), max_bytes);

    for index in 0..40 {
        EventSink::write(&sink, &event(index, 40)).unwrap();
        assert!(std::fs::metadata(&path).unwrap().len() <= max_bytes);
    }

    let events = EventSink::read(&sink, usize::MAX).unwrap();
    assert!(!events.is_empty());
    assert_eq!(events.last().unwrap().name.as_deref(), Some("event-39"));
    assert!(events.len() < 40, "small test budget should have compacted");
    assert!(
        !sibling_path(&path, COMPACTION_TEMP_SUFFIX)
            .unwrap()
            .exists()
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            std::fs::metadata(event_lock_path(&path).unwrap())
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    }
}

#[test]
fn oversized_record_is_rejected_without_changing_the_ledger() {
    let temporary = tempfile::tempdir().unwrap();
    let path = temporary.path().join("events.ndjson");
    let sink = TestSink::with_max_bytes(path.clone(), 256);
    EventSink::write(&sink, &event(1, 1)).unwrap();
    let before = std::fs::read(&path).unwrap();

    let result = EventSink::write(&sink, &event(2, 1_024));

    assert!(matches!(result, Err(EventError::Invalid(_))));
    assert_eq!(std::fs::read(path).unwrap(), before);
}

#[test]
fn finite_read_seeks_past_an_old_malformed_prefix() {
    let temporary = tempfile::tempdir().unwrap();
    let path = temporary.path().join("events.ndjson");
    let sink = TestSink::new(path.clone());
    let first = serde_json::to_vec(&event(1, 1)).unwrap();
    let last = serde_json::to_vec(&event(2, 1)).unwrap();
    let mut bytes = vec![b'x'; (TAIL_READ_CHUNK_BYTES * 2) as usize];
    bytes.push(b'\n');
    bytes.extend(first);
    bytes.push(b'\n');
    bytes.extend(last);
    bytes.push(b'\n');
    std::fs::write(&path, bytes).unwrap();

    let events = EventSink::read(&sink, 1).unwrap();

    assert_eq!(events.len(), 1);
    assert_eq!(events[0].name.as_deref(), Some("event-2"));
}

#[cfg(unix)]
#[test]
fn compaction_rejects_a_symlink_temp_without_touching_its_target() {
    use std::os::unix::fs::symlink;

    let temporary = tempfile::tempdir().unwrap();
    let path = temporary.path().join("events.ndjson");
    let first = event(1, 1);
    let first_bytes = serde_json::to_vec(&first).unwrap().len() as u64 + 1;
    let sink = TestSink::with_max_bytes(path.clone(), first_bytes + 8);
    EventSink::write(&sink, &first).unwrap();
    let before = std::fs::read(&path).unwrap();

    let outside = temporary.path().join("outside");
    std::fs::write(&outside, b"owner data").unwrap();
    symlink(
        &outside,
        sibling_path(&path, COMPACTION_TEMP_SUFFIX).unwrap(),
    )
    .unwrap();

    assert!(EventSink::write(&sink, &event(2, 1)).is_err());
    assert_eq!(std::fs::read(&outside).unwrap(), b"owner data");
    assert_eq!(std::fs::read(&path).unwrap(), before);
}
