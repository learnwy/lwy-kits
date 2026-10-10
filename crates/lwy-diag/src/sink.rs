//! Bounded rolling NDJSON event stream + the EventSink abstraction.
//!
//! The writer, `read`, and usage queries all coordinate through a stable sibling advisory lock
//! in the same directory, so the data file can be atomically replaced during compaction. The lock
//! is an advisory contract; an external writer that does not honor it can still cause lost
//! writes or corruption (in particular, same-length in-place overwrites cannot be reliably
//! detected).

use crate::{Event, EventError};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::ffi::OsString;
use std::fs::{File, Metadata, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::marker::PhantomData;
use std::path::{Path, PathBuf};

/// Default byte cap on the retained event stream (rolling window). Exceeding it triggers
/// compaction.
pub const MAX_EVENT_STREAM_BYTES: u64 = 64 * 1024 * 1024;

const LOCK_SUFFIX: &str = ".lock";
const COMPACTION_TEMP_SUFFIX: &str = ".compact.tmp";
const TAIL_READ_CHUNK_BYTES: u64 = 64 * 1024;

/// Event sink over the host's source vocabulary `S`: write + tail read.
pub trait EventSink<S>: Send + Sync {
    /// Append one event. A failure leaves the stream as it was.
    fn write(&self, event: &Event<S>) -> Result<(), EventError>;
    /// The last `limit` events, oldest first (`usize::MAX` reads the whole retained stream).
    fn read(&self, limit: usize) -> Result<Vec<Event<S>>, EventError>;
}

/// A bounded NDJSON event stream at a host-chosen path.
///
/// Files are created owner-only (`0600` on Unix); a stable sibling `<file>.lock` coordinates
/// writers, readers, and compaction.
pub struct NdjsonSink<S> {
    path: PathBuf,
    max_bytes: u64,
    source: PhantomData<fn() -> S>,
}

impl<S> NdjsonSink<S> {
    /// A stream at `path` with the default [`MAX_EVENT_STREAM_BYTES`] budget.
    pub fn new(path: PathBuf) -> Self {
        Self::with_max_bytes(path, MAX_EVENT_STREAM_BYTES)
    }

    /// A stream at `path` retaining at most `max_bytes`.
    pub fn with_max_bytes(path: PathBuf, max_bytes: u64) -> Self {
        Self {
            path,
            max_bytes,
            source: PhantomData,
        }
    }
}

impl<S: Serialize + DeserializeOwned> EventSink<S> for NdjsonSink<S> {
    fn write(&self, event: &Event<S>) -> Result<(), EventError> {
        let mut record = serde_json::to_vec(event)?;
        record.push(b'\n');
        if record.len() as u64 > self.max_bytes {
            return Err(EventError::Invalid(format!(
                "event record exceeds the {} byte stream limit",
                self.max_bytes
            )));
        }

        let directory = self.path.parent().unwrap_or(Path::new("."));
        std::fs::create_dir_all(directory)?;
        reject_symlink_or_non_regular(directory, true)?;

        let (lock_path, lock_file) = open_coordination_lock(&self.path)?;
        lock_file.lock()?;
        ensure_open_regular_matches_path(&lock_file, &lock_path)?;

        let mut data_file = open_data_file(&self.path)?;
        // Stay compatible with old writers that lock only the data inode; the stable sibling lock
        // is the authoritative coordination point.
        data_file.lock()?;
        if append_if_fits(&mut data_file, &self.path, &record, self.max_bytes)? {
            return Ok(());
        }

        replace_with_compacted_tail::<S>(
            directory,
            &self.path,
            &mut data_file,
            &record,
            self.max_bytes,
        )?;
        Ok(())
    }

    fn read(&self, limit: usize) -> Result<Vec<Event<S>>, EventError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let directory = self.path.parent().unwrap_or(Path::new("."));
        match std::fs::symlink_metadata(directory) {
            Ok(_) => reject_symlink_or_non_regular(directory, true)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error.into()),
        }

        let (lock_path, lock_file) = open_coordination_lock(&self.path)?;
        lock_file.lock_shared()?;
        ensure_open_regular_matches_path(&lock_file, &lock_path)?;

        let mut data_file = match open_existing_data_file(&self.path)? {
            Some(file) => file,
            None => return Ok(Vec::new()),
        };
        data_file.lock_shared()?;
        let declared_bytes = data_file.metadata()?.len();
        if declared_bytes > self.max_bytes {
            return Err(EventError::Invalid(format!(
                "event stream exceeds the {} byte retained limit",
                self.max_bytes
            )));
        }

        let events = read_event_tail(&mut data_file, declared_bytes, limit, self.max_bytes)?;
        ensure_open_regular_matches_path(&data_file, &self.path)?;
        if data_file.metadata()?.len() != declared_bytes {
            return Err(io::Error::other(
                "event stream changed while the stable coordination lock was held",
            )
            .into());
        }
        Ok(events)
    }
}

fn append_if_fits(
    file: &mut File,
    data_path: &Path,
    record: &[u8],
    max_bytes: u64,
) -> io::Result<bool> {
    let current_bytes = file.metadata()?.len();
    let needs_line_break = if current_bytes == 0 {
        false
    } else {
        file.seek(SeekFrom::End(-1))?;
        let mut last_byte = [0_u8; 1];
        file.read_exact(&mut last_byte)?;
        last_byte[0] != b'\n'
    };
    let added_bytes = (record.len() as u64)
        .checked_add(u64::from(needs_line_break))
        .ok_or_else(|| io::Error::other("event stream size overflow"))?;
    let Some(expected_bytes) = current_bytes.checked_add(added_bytes) else {
        return Err(io::Error::other("event stream size overflow"));
    };
    if current_bytes > max_bytes || expected_bytes > max_bytes {
        return Ok(false);
    }

    file.seek(SeekFrom::End(0))?;
    if needs_line_break {
        file.write_all(b"\n")?;
    }
    file.write_all(record)?;
    file.sync_data()?;
    ensure_open_regular_matches_path(file, data_path)?;
    if file.metadata()?.len() != expected_bytes {
        return Err(io::Error::other(
            "event stream changed during append despite the coordination lock",
        ));
    }
    Ok(true)
}

fn replace_with_compacted_tail<S: Serialize + DeserializeOwned>(
    directory: &Path,
    data_path: &Path,
    data_file: &mut File,
    new_record: &[u8],
    max_bytes: u64,
) -> Result<(), EventError> {
    let source_bytes = data_file.metadata()?.len();
    let valid_records = read_recent_valid_records::<S>(data_file, source_bytes, max_bytes)?;

    // Leave about a quarter of headroom so that, once the cap is reached, not every new event
    // triggers a compaction.
    let target_bytes = (max_bytes - max_bytes / 4).max(new_record.len() as u64);
    let mut retained_bytes = new_record.len() as u64;
    let mut retained_reverse = Vec::new();
    for record in valid_records.into_iter().rev() {
        let record_bytes = (record.len() as u64)
            .checked_add(1)
            .ok_or_else(|| EventError::Invalid("retained event size overflow".to_string()))?;
        if retained_bytes
            .checked_add(record_bytes)
            .is_none_or(|total| total > target_bytes)
        {
            break;
        }
        retained_bytes += record_bytes;
        retained_reverse.push(record);
    }

    let temp_path = sibling_path(data_path, COMPACTION_TEMP_SUFFIX)?;
    let mut temp_file = open_reusable_temp_file(&temp_path)?;
    for record in retained_reverse.iter().rev() {
        temp_file.write_all(record)?;
        temp_file.write_all(b"\n")?;
    }
    temp_file.write_all(new_record)?;
    temp_file.sync_all()?;

    ensure_open_regular_matches_path(&temp_file, &temp_path)?;
    if temp_file.metadata()?.len() != retained_bytes || retained_bytes > max_bytes {
        return Err(EventError::Invalid(
            "compacted event stream violated its byte budget".to_string(),
        ));
    }
    ensure_open_regular_matches_path(data_file, data_path)?;
    if data_file.metadata()?.len() != source_bytes {
        return Err(io::Error::other(
            "event stream changed during compaction despite the coordination lock",
        )
        .into());
    }

    std::fs::rename(&temp_path, data_path)?;
    ensure_open_regular_matches_path(&temp_file, data_path)?;
    sync_directory(directory)?;
    Ok(())
}

fn read_recent_valid_records<S: Serialize + DeserializeOwned>(
    file: &mut File,
    source_bytes: u64,
    max_bytes: u64,
) -> Result<Vec<Vec<u8>>, EventError> {
    let start = source_bytes.saturating_sub(max_bytes);
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::with_capacity((source_bytes - start) as usize);
    let mut limited = file.take(max_bytes + 1);
    limited.read_to_end(&mut bytes)?;
    if bytes.len() as u64 > max_bytes {
        return Err(io::Error::other(
            "event stream grew during compaction despite the coordination lock",
        )
        .into());
    }
    let bytes = if start == 0 {
        bytes.as_slice()
    } else if let Some(boundary) = bytes.iter().position(|byte| *byte == b'\n') {
        &bytes[boundary + 1..]
    } else {
        return Ok(Vec::new());
    };

    let mut records = Vec::new();
    for line in bytes.split(|byte| *byte == b'\n') {
        let line = trim_ascii_whitespace(line);
        if line.is_empty() {
            continue;
        }
        let stream = serde_json::Deserializer::from_slice(line).into_iter::<Event<S>>();
        for event in stream {
            match event {
                Ok(event) => records.push(serde_json::to_vec(&event)?),
                // Torn or invalid physical lines do not enter the retained tail.
                Err(_) => break,
            }
        }
    }
    Ok(records)
}

fn read_event_tail<S: DeserializeOwned>(
    file: &mut File,
    declared_bytes: u64,
    limit: usize,
    max_bytes: u64,
) -> Result<Vec<Event<S>>, EventError> {
    let mut requested_bytes = if limit == usize::MAX {
        declared_bytes
    } else {
        TAIL_READ_CHUNK_BYTES.min(declared_bytes)
    };

    loop {
        let start = declared_bytes - requested_bytes;
        file.seek(SeekFrom::Start(start))?;
        let mut bytes = vec![0_u8; requested_bytes as usize];
        file.read_exact(&mut bytes)?;

        let complete_suffix = if start == 0 {
            bytes.as_slice()
        } else if let Some(boundary) = bytes.iter().position(|byte| *byte == b'\n') {
            &bytes[boundary + 1..]
        } else {
            &[]
        };
        if !complete_suffix.is_empty() || start == 0 {
            let mut events = parse_event_stream_strict(complete_suffix)?;
            if events.len() >= limit || start == 0 {
                if events.len() > limit {
                    events = events.split_off(events.len() - limit);
                }
                return Ok(events);
            }
        }

        let next_bytes = requested_bytes
            .saturating_mul(2)
            .min(declared_bytes)
            .min(max_bytes);
        if next_bytes == requested_bytes {
            return Err(EventError::Invalid(
                "could not find a complete event boundary within the retained stream".to_string(),
            ));
        }
        requested_bytes = next_bytes;
    }
}

fn parse_event_stream_strict<S: DeserializeOwned>(
    bytes: &[u8],
) -> Result<Vec<Event<S>>, EventError> {
    serde_json::Deserializer::from_slice(bytes)
        .into_iter::<Event<S>>()
        .collect::<Result<Vec<_>, _>>()
        .map_err(EventError::from)
}

pub(crate) fn event_lock_path(data_path: &Path) -> io::Result<PathBuf> {
    sibling_path(data_path, LOCK_SUFFIX)
}

pub(crate) fn open_coordination_lock(data_path: &Path) -> io::Result<(PathBuf, File)> {
    let lock_path = event_lock_path(data_path)?;
    reject_symlink_or_non_regular(&lock_path, false)?;
    let mut options = OpenOptions::new();
    options.create(true).read(true).write(true);
    apply_create_mode(&mut options);
    let file = options.open(&lock_path)?;
    ensure_open_regular_matches_path(&file, &lock_path)?;
    set_private_mode(&file)?;
    Ok((lock_path, file))
}

fn open_data_file(path: &Path) -> io::Result<File> {
    reject_symlink_or_non_regular(path, false)?;
    let mut options = OpenOptions::new();
    options.create(true).read(true).write(true);
    apply_create_mode(&mut options);
    let file = options.open(path)?;
    ensure_open_regular_matches_path(&file, path)?;
    set_private_mode(&file)?;
    Ok(file)
}

fn open_existing_data_file(path: &Path) -> io::Result<Option<File>> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => reject_symlink_or_non_regular(path, false)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    }
    let file = OpenOptions::new().read(true).open(path)?;
    ensure_open_regular_matches_path(&file, path)?;
    Ok(Some(file))
}

fn open_reusable_temp_file(path: &Path) -> io::Result<File> {
    reject_symlink_or_non_regular(path, false)?;
    let mut options = OpenOptions::new();
    options.create(true).read(true).write(true);
    apply_create_mode(&mut options);
    let file = options.open(path)?;
    ensure_open_regular_matches_path(&file, path)?;
    set_private_mode(&file)?;
    file.set_len(0)?;
    Ok(file)
}

fn sibling_path(path: &Path, suffix: &str) -> io::Result<PathBuf> {
    let file_name = path.file_name().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("event path has no file name: {}", path.display()),
        )
    })?;
    let mut sibling_name = OsString::from(file_name);
    sibling_name.push(suffix);
    Ok(path.with_file_name(sibling_name))
}

fn reject_symlink_or_non_regular(path: &Path, allow_directory: bool) -> io::Result<()> {
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if metadata.file_type().is_symlink()
        || !(metadata.is_file() || (allow_directory && metadata.is_dir()))
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!(
                "event path is not a permitted regular path: {}",
                path.display()
            ),
        ));
    }
    Ok(())
}

pub(crate) fn ensure_open_regular_matches_path(file: &File, path: &Path) -> io::Result<()> {
    let path_metadata = std::fs::symlink_metadata(path)?;
    let open_metadata = file.metadata()?;
    if path_metadata.file_type().is_symlink()
        || !path_metadata.is_file()
        || !open_metadata.is_file()
        || !same_physical_file(&path_metadata, &open_metadata)
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!(
                "event path changed or is not a regular file: {}",
                path.display()
            ),
        ));
    }
    Ok(())
}

#[cfg(unix)]
fn same_physical_file(left: &Metadata, right: &Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    left.dev() == right.dev() && left.ino() == right.ino()
}

#[cfg(not(unix))]
fn same_physical_file(_left: &Metadata, _right: &Metadata) -> bool {
    true
}

#[cfg(unix)]
fn apply_create_mode(options: &mut OpenOptions) {
    use std::os::unix::fs::OpenOptionsExt;
    options.mode(0o600);
}

#[cfg(not(unix))]
fn apply_create_mode(_options: &mut OpenOptions) {}

#[cfg(unix)]
fn set_private_mode(file: &File) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    file.set_permissions(std::fs::Permissions::from_mode(0o600))
}

#[cfg(not(unix))]
fn set_private_mode(_file: &File) -> io::Result<()> {
    Ok(())
}

#[cfg(unix)]
fn sync_directory(directory: &Path) -> io::Result<()> {
    File::open(directory)?.sync_all()
}

#[cfg(not(unix))]
fn sync_directory(_directory: &Path) -> io::Result<()> {
    Ok(())
}

fn trim_ascii_whitespace(mut bytes: &[u8]) -> &[u8] {
    while bytes.first().is_some_and(u8::is_ascii_whitespace) {
        bytes = &bytes[1..];
    }
    while bytes.last().is_some_and(u8::is_ascii_whitespace) {
        bytes = &bytes[..bytes.len() - 1];
    }
    bytes
}

/// A sink that discards everything (tests / telemetry disabled).
pub struct NullSink;

impl<S> EventSink<S> for NullSink {
    fn write(&self, _event: &Event<S>) -> Result<(), EventError> {
        Ok(())
    }
    fn read(&self, _limit: usize) -> Result<Vec<Event<S>>, EventError> {
        Ok(vec![])
    }
}

#[cfg(test)]
mod tests {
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
}
