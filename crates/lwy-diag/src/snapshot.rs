//! A bounded byte snapshot of an event stream, coordinated with [`crate::NdjsonSink`] writers.
//!
//! The reader takes the stream's stable sibling lock (shared), verifies that the opened file is
//! the same physical regular file as the path before, under, and after the read, and refuses a
//! stream larger than the caller's budget. It never modifies the stream. Interpreting the bytes
//! (which records count, how they aggregate) is the host's query.

use crate::sink::{ensure_open_regular_matches_path, open_coordination_lock};
use std::fs::{File, Metadata, OpenOptions};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Why a snapshot could not be taken.
#[derive(Debug, Error)]
pub enum SnapshotError {
    /// File access or coordination failed.
    #[error("{0}")]
    Io(#[from] io::Error),
    /// The stream directory or file is a symlink or not a regular path.
    #[error("not a regular path: {0}")]
    UnsafePath(PathBuf),
    /// The stream exceeds the caller's byte budget.
    #[error(
        "stream exceeds the {max_bytes} byte read limit (observed at least {observed_bytes} bytes)"
    )]
    TooLarge {
        /// Bytes observed so far (a lower bound).
        observed_bytes: u64,
        /// The caller's budget.
        max_bytes: u64,
    },
    /// The stream's length changed while it was read under the shared lock (a writer that does
    /// not take the coordination lock).
    #[error("stream changed during the shared-lock read")]
    Changed,
}

/// Read the whole stream at `path` under the writer's shared lock, refusing more than
/// `max_bytes`. A missing directory or file is `Ok(None)`.
pub fn read_locked_snapshot(path: &Path, max_bytes: u64) -> Result<Option<Vec<u8>>, SnapshotError> {
    let directory = path.parent().unwrap_or(Path::new("."));
    match std::fs::symlink_metadata(directory) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
            return Err(SnapshotError::UnsafePath(directory.to_path_buf()));
        }
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    }

    let (lock_path, lock_file) = open_coordination_lock(path)?;
    lock_file.lock_shared()?;
    ensure_open_regular_matches_path(&lock_file, &lock_path)?;

    let path_before_open = match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
            return Err(SnapshotError::UnsafePath(path.to_path_buf()));
        }
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let mut file = OpenOptions::new().read(true).open(path)?;
    ensure_open_file_matches(path, &path_before_open, &file)?;

    // Stay compatible with old writers that lock only the data inode; the authoritative
    // coordination point is the sibling lock above.
    file.lock_shared()?;
    let path_under_lock = std::fs::symlink_metadata(path)?;
    ensure_open_file_matches(path, &path_under_lock, &file)?;
    let declared_bytes = file.metadata()?.len();
    if declared_bytes > max_bytes {
        return Err(SnapshotError::TooLarge {
            observed_bytes: declared_bytes,
            max_bytes,
        });
    }

    let mut bytes = Vec::with_capacity(declared_bytes as usize);
    {
        let mut limited = (&mut file).take(max_bytes + 1);
        limited.read_to_end(&mut bytes)?;
    }
    if bytes.len() as u64 > max_bytes {
        return Err(SnapshotError::TooLarge {
            observed_bytes: bytes.len() as u64,
            max_bytes,
        });
    }

    let path_after_read = std::fs::symlink_metadata(path)?;
    ensure_open_file_matches(path, &path_after_read, &file)?;
    if file.metadata()?.len() != bytes.len() as u64 {
        return Err(SnapshotError::Changed);
    }
    Ok(Some(bytes))
}

fn ensure_open_file_matches(
    path: &Path,
    path_metadata: &Metadata,
    file: &File,
) -> Result<(), SnapshotError> {
    if path_metadata.file_type().is_symlink() || !path_metadata.is_file() {
        return Err(SnapshotError::UnsafePath(path.to_path_buf()));
    }
    let open_metadata = file.metadata()?;
    if !open_metadata.is_file() || !same_physical_file(path_metadata, &open_metadata) {
        return Err(SnapshotError::UnsafePath(path.to_path_buf()));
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

#[cfg(test)]
#[expect(
    clippy::disallowed_methods,
    reason = "the kit's own tests construct the sink it defines; products open it through their owned stream"
)]
mod tests {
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
}
